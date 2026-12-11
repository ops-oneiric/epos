//! The analyzer's compiled form: one flat, little-endian byte file that is
//! memory-mapped and read in place, so loading costs no parsing and no
//! per-form allocation (PLAN §10.3: cold start < 600 ms, memory < 250 MB).
//!
//! Layout: the magic `EPOSMRF1`, then nine sections, each a u64 byte length
//! followed by its bytes, padded to 8 bytes:
//!
//! | # | Section | Record |
//! |---|---|---|
//! | 0 | counts | lexemes, entries, keys, tags (u32 each) |
//! | 1 | tags | 9 bytes (AGLDT positions) |
//! | 2 | lexemes | lemma offset u32, gloss offset u32, lemma len u16, gloss len u16 |
//! | 3 | entries | lexeme u32, surface offset u32, morphemes offset u32, tag index << 2 \| source u16, surface len u8, morphemes len u8 |
//! | 4 | key starts | u32 per folded key, plus one: entries of key k are `starts[k]..starts[k+1]` |
//! | 5 | by lexeme | entry ids (u32) grouped by lexeme |
//! | 6 | lexeme starts | u32 per lexeme, plus one, into section 5 |
//! | 7 | fst | folded form → key index |
//! | 8 | strings | UTF-8 pool, deduplicated |

use std::collections::{BTreeMap, HashMap};
use std::io;
use std::path::Path;
use std::sync::Arc;

use crate::generate::{LexemeForms, Src};
use crate::greek::fold;
use crate::tag::Tag;

const MAGIC: &[u8; 8] = b"EPOSMRF1";
const SECTIONS: usize = 9;
const LEX_REC: usize = 12;
const ENTRY_REC: usize = 16;

/// The bytes of a store: in memory (just built) or mapped from a file.
pub enum Bytes {
    Owned(Vec<u8>),
    Mapped(memmap2::Mmap),
}

impl AsRef<[u8]> for Bytes {
    fn as_ref(&self) -> &[u8] {
        match self {
            Bytes::Owned(v) => v,
            Bytes::Mapped(m) => m,
        }
    }
}

/// A byte range of a shared buffer (the fst map reads its section in place).
#[derive(Clone)]
pub struct Slice {
    bytes: Arc<Bytes>,
    off: usize,
    len: usize,
}

impl AsRef<[u8]> for Slice {
    fn as_ref(&self) -> &[u8] {
        &AsRef::<[u8]>::as_ref(&*self.bytes)[self.off..self.off + self.len]
    }
}

#[derive(Clone)]
pub struct Store {
    bytes: Arc<Bytes>,
    sec: [(usize, usize); SECTIONS],
    pub n_lexemes: u32,
    pub n_entries: u32,
    pub n_keys: u32,
}

fn u16_at(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}

fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

impl Store {
    pub fn open(path: &Path) -> io::Result<Store> {
        let file = std::fs::File::open(path)?;
        // SAFETY: the file is a read-only asset; Epos never writes to it while
        // it is mapped (a rebuild writes a new file and renames it into place).
        let map = unsafe { memmap2::Mmap::map(&file)? };
        Store::from_bytes(Bytes::Mapped(map))
    }

    pub fn from_bytes(bytes: Bytes) -> io::Result<Store> {
        let b = bytes.as_ref();
        if b.len() < 8 || &b[..8] != MAGIC {
            return Err(io::Error::other("not an Epos morphology file"));
        }
        let mut sec = [(0, 0); SECTIONS];
        let mut at = 8;
        for s in sec.iter_mut() {
            if at + 8 > b.len() {
                return Err(io::Error::other("truncated morphology file"));
            }
            let len = u64::from_le_bytes(b[at..at + 8].try_into().unwrap()) as usize;
            at += 8;
            if at + len > b.len() {
                return Err(io::Error::other("truncated morphology file"));
            }
            *s = (at, len);
            at += len.div_ceil(8) * 8;
        }
        let c = &b[sec[0].0..];
        let (n_lexemes, n_entries, n_keys) = (u32_at(c, 0), u32_at(c, 4), u32_at(c, 8));
        Ok(Store {
            bytes: Arc::new(bytes),
            sec,
            n_lexemes,
            n_entries,
            n_keys,
        })
    }

    fn section(&self, i: usize) -> &[u8] {
        let (off, len) = self.sec[i];
        &AsRef::<[u8]>::as_ref(&*self.bytes)[off..off + len]
    }

    /// The fst section, for `fst::Map`.
    pub fn fst_slice(&self) -> Slice {
        Slice {
            bytes: self.bytes.clone(),
            off: self.sec[7].0,
            len: self.sec[7].1,
        }
    }

    pub fn byte_len(&self) -> usize {
        AsRef::<[u8]>::as_ref(&*self.bytes).len()
    }

    fn string(&self, off: u32, len: usize) -> &str {
        let pool = self.section(8);
        let s = &pool[off as usize..off as usize + len];
        // Built from &str, so always valid UTF-8; checked lazily for safety.
        std::str::from_utf8(s).unwrap_or("")
    }

    pub fn lemma(&self, lex: u32) -> &str {
        let r = &self.section(2)[lex as usize * LEX_REC..];
        self.string(u32_at(r, 0), u16_at(r, 8) as usize)
    }

    pub fn gloss(&self, lex: u32) -> &str {
        let r = &self.section(2)[lex as usize * LEX_REC..];
        self.string(u32_at(r, 4), u16_at(r, 10) as usize)
    }

    fn entry_rec(&self, e: u32) -> &[u8] {
        &self.section(3)[e as usize * ENTRY_REC..(e as usize + 1) * ENTRY_REC]
    }

    pub fn entry_lexeme(&self, e: u32) -> u32 {
        u32_at(self.entry_rec(e), 0)
    }

    pub fn surface(&self, e: u32) -> &str {
        let r = self.entry_rec(e);
        self.string(u32_at(r, 4), r[14] as usize)
    }

    pub fn morphemes(&self, e: u32) -> &str {
        let r = self.entry_rec(e);
        self.string(u32_at(r, 8), r[15] as usize)
    }

    pub fn tag(&self, e: u32) -> Tag {
        let t = (u16_at(self.entry_rec(e), 12) >> 2) as usize;
        let tags = self.section(1);
        let mut a = [0u8; 9];
        a.copy_from_slice(&tags[t * 9..t * 9 + 9]);
        Tag(a)
    }

    pub fn src(&self, e: u32) -> Src {
        match u16_at(self.entry_rec(e), 12) & 3 {
            0 => Src::Rule,
            1 => Src::Table,
            2 => Src::Lexical,
            _ => Src::Variant,
        }
    }

    /// Entries whose folded form is key `k`.
    pub fn key_entries(&self, k: u32) -> std::ops::Range<u32> {
        let s = self.section(4);
        u32_at(s, k as usize * 4)..u32_at(s, k as usize * 4 + 4)
    }

    /// Entries of a lexeme.
    pub fn lexeme_entries(&self, lex: u32) -> impl Iterator<Item = u32> + '_ {
        let s = self.section(6);
        let (a, b) = (u32_at(s, lex as usize * 4), u32_at(s, lex as usize * 4 + 4));
        let ids = self.section(5);
        (a..b).map(move |i| u32_at(ids, i as usize * 4))
    }

    /// Compile generated forms into store bytes.
    pub fn build(all: Vec<LexemeForms>) -> io::Result<Vec<u8>> {
        let mut pool: Vec<u8> = Vec::new();
        let mut interned: HashMap<String, u32> = HashMap::new();
        let mut intern = |s: &str, pool: &mut Vec<u8>| -> u32 {
            if let Some(&o) = interned.get(s) {
                return o;
            }
            let o = pool.len() as u32;
            pool.extend_from_slice(s.as_bytes());
            interned.insert(s.to_string(), o);
            o
        };
        let mut tags: Vec<Tag> = Vec::new();
        let mut tag_ix: HashMap<Tag, u16> = HashMap::new();
        let mut lex_recs: Vec<u8> = Vec::with_capacity(all.len() * LEX_REC);
        // (folded key, lexeme, surface off, morph off, tag<<2|src, surface len, morph len)
        let mut rows: Vec<(String, u32, u32, u32, u16, u8, u8)> = Vec::new();
        let too_long = |what: &str, s: &str| io::Error::other(format!("{what} too long: {s}"));
        for (li, lf) in all.iter().enumerate() {
            let lo = intern(&lf.lemma, &mut pool);
            let go = intern(&lf.gloss, &mut pool);
            let ll = u16::try_from(lf.lemma.len()).map_err(|_| too_long("lemma", &lf.lemma))?;
            let gl = lf.gloss.len().min(u16::MAX as usize) as u16;
            lex_recs.extend_from_slice(&lo.to_le_bytes());
            lex_recs.extend_from_slice(&go.to_le_bytes());
            lex_recs.extend_from_slice(&ll.to_le_bytes());
            lex_recs.extend_from_slice(&gl.to_le_bytes());
            for g in &lf.forms {
                let t = match tag_ix.get(&g.tag) {
                    Some(&t) => t,
                    None => {
                        let t = tags.len() as u16;
                        if t >= 1 << 14 {
                            return Err(io::Error::other("too many distinct tags"));
                        }
                        tags.push(g.tag);
                        tag_ix.insert(g.tag, t);
                        t
                    }
                };
                let src = match g.src {
                    Src::Rule => 0,
                    Src::Table => 1,
                    Src::Lexical => 2,
                    Src::Variant => 3,
                };
                let sl = u8::try_from(g.surface.len()).map_err(|_| too_long("form", &g.surface))?;
                let ml = u8::try_from(g.morphemes.len()).unwrap_or(0);
                let morph = if ml == 0 { "" } else { g.morphemes.as_str() };
                rows.push((
                    fold(&g.surface),
                    li as u32,
                    intern(&g.surface, &mut pool),
                    intern(morph, &mut pool),
                    t << 2 | src,
                    sl,
                    ml,
                ));
            }
        }
        // Group entries by folded key (stable: the generator's order within a key).
        let mut order: Vec<u32> = (0..rows.len() as u32).collect();
        order.sort_by(|&a, &b| rows[a as usize].0.cmp(&rows[b as usize].0));
        let mut entries: Vec<u8> = Vec::with_capacity(rows.len() * ENTRY_REC);
        let mut key_starts: Vec<u32> = Vec::new();
        let mut keys: BTreeMap<&str, u64> = BTreeMap::new();
        let mut new_of_old: Vec<u32> = vec![0; rows.len()];
        let mut prev: Option<&str> = None;
        for (new_id, &old) in order.iter().enumerate() {
            let r = &rows[old as usize];
            if prev != Some(r.0.as_str()) {
                keys.insert(&r.0, key_starts.len() as u64);
                key_starts.push(new_id as u32);
                prev = Some(&r.0);
            }
            new_of_old[old as usize] = new_id as u32;
            entries.extend_from_slice(&r.1.to_le_bytes());
            entries.extend_from_slice(&r.2.to_le_bytes());
            entries.extend_from_slice(&r.3.to_le_bytes());
            entries.extend_from_slice(&r.4.to_le_bytes());
            entries.push(r.5);
            entries.push(r.6);
        }
        key_starts.push(rows.len() as u32);
        let fst = fst::Map::from_iter(keys.iter().map(|(k, v)| (*k, *v)))
            .map_err(|e| io::Error::other(e.to_string()))?
            .into_fst()
            .into_inner();
        // A lexeme's forms in generation order (E5 takes the first match).
        let mut per_lex: Vec<Vec<u32>> = vec![Vec::new(); all.len()];
        for (old, r) in rows.iter().enumerate() {
            per_lex[r.1 as usize].push(new_of_old[old]);
        }
        let mut by_lex: Vec<u8> = Vec::with_capacity(rows.len() * 4);
        let mut lex_starts: Vec<u8> = Vec::new();
        let mut n = 0u32;
        for ids in &per_lex {
            lex_starts.extend_from_slice(&n.to_le_bytes());
            for id in ids {
                by_lex.extend_from_slice(&id.to_le_bytes());
            }
            n += ids.len() as u32;
        }
        lex_starts.extend_from_slice(&n.to_le_bytes());

        let mut counts = Vec::new();
        for c in [all.len(), rows.len(), key_starts.len() - 1, tags.len()] {
            counts.extend_from_slice(&(c as u32).to_le_bytes());
        }
        let tag_bytes: Vec<u8> = tags.iter().flat_map(|t| t.0).collect();
        let ks: Vec<u8> = key_starts.iter().flat_map(|k| k.to_le_bytes()).collect();
        let mut out = MAGIC.to_vec();
        for s in [
            &counts,
            &tag_bytes,
            &lex_recs,
            &entries,
            &ks,
            &by_lex,
            &lex_starts,
            &fst,
            &pool,
        ] {
            out.extend_from_slice(&(s.len() as u64).to_le_bytes());
            out.extend_from_slice(s);
            while !out.len().is_multiple_of(8) {
                out.push(0);
            }
        }
        Ok(out)
    }
}
