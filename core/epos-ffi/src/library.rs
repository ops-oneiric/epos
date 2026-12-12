//! The reader's library (PLAN §5.5, D14): Greek texts with every word's
//! lemma and tag worked out at build time (`examples/library.rs`).
//!
//! One file, `build/library.bin` under the grammar root, little-endian:
//!
//! ```text
//! "EPOSLIB1"  u32 index length  index (JSON)  sections…
//! ```
//!
//! The index lists the works (id, author, title, citation levels, units,
//! words, and the offset and length of each work's section) and where the
//! table of analyses lies. A work's section is read on its own, so opening a
//! work never loads the rest of the library. In it, per unit:
//!
//! ```text
//! ref  text  marks: n × (offset, kind, label)  words: n × analysis id
//! ```
//!
//! Strings are a varint length and UTF-8 bytes; numbers are varints. Mark
//! offsets count characters (Unicode scalars) of the text. Analysis ids
//! number the lines of the analyses section (`lemma\ttag\n`), from 1; the
//! n-th id belongs to the n-th word token of `epos_syntax::token::tokenize`.

use epos_syntax::token::tokenize;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const MAGIC: &[u8; 8] = b"EPOSLIB1";
/// Most units one `read` returns, and the words after which it stops
/// (Aristotle's units are whole chapters of up to ~3,000 words).
const MAX_UNITS: usize = 400;
const MAX_WORDS: usize = 4000;

#[derive(Serialize, Deserialize, Clone)]
pub struct WorkInfo {
    pub id: String,
    pub author: String,
    pub title: String,
    pub levels: Vec<String>,
    pub units: u32,
    pub words: u32,
    pub offset: u64,
    pub len: u64,
}

#[derive(Serialize, Deserialize)]
struct Index {
    works: Vec<WorkInfo>,
    analyses: (u64, u64),
}

/// A unit of a work as the builder gives it.
pub struct Unit {
    pub reference: String,
    pub text: String,
    /// (character offset, kind, label)
    pub marks: Vec<(u32, String, String)>,
    /// One analysis id per word token, in order.
    pub analyses: Vec<u32>,
}

pub struct Work {
    pub id: String,
    pub author: String,
    pub title: String,
    pub levels: Vec<String>,
    pub units: Vec<Unit>,
}

fn put_varint(out: &mut Vec<u8>, mut n: u64) {
    while n >= 0x80 {
        out.push((n as u8) | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    put_varint(out, s.len() as u64);
    out.extend_from_slice(s.as_bytes());
}

struct Cursor<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Cursor<'a> {
    fn varint(&mut self) -> Result<u64, String> {
        let mut n = 0u64;
        let mut shift = 0;
        loop {
            let byte = *self.b.get(self.i).ok_or("library: truncated section")?;
            self.i += 1;
            n |= u64::from(byte & 0x7f) << shift;
            if byte < 0x80 {
                return Ok(n);
            }
            shift += 7;
            if shift > 63 {
                return Err("library: bad number".into());
            }
        }
    }
    fn str(&mut self) -> Result<&'a str, String> {
        let n = self.varint()? as usize;
        let s = self
            .b
            .get(self.i..self.i + n)
            .ok_or("library: truncated section")?;
        self.i += n;
        std::str::from_utf8(s).map_err(|_| "library: bad text".to_string())
    }
}

/// Write the library file: works in the given order, then the analyses.
pub fn write(path: &Path, works: &[Work], analyses: &[(String, String)]) -> io::Result<()> {
    let mut body: Vec<u8> = Vec::new();
    let mut infos = Vec::new();
    for w in works {
        let start = body.len() as u64;
        let mut words = 0u32;
        put_varint(&mut body, w.units.len() as u64);
        for u in &w.units {
            put_str(&mut body, &u.reference);
            put_str(&mut body, &u.text);
            put_varint(&mut body, u.marks.len() as u64);
            for (at, kind, label) in &u.marks {
                put_varint(&mut body, u64::from(*at));
                put_str(&mut body, kind);
                put_str(&mut body, label);
            }
            put_varint(&mut body, u.analyses.len() as u64);
            for a in &u.analyses {
                put_varint(&mut body, u64::from(*a));
            }
            words += u.analyses.len() as u32;
        }
        infos.push(WorkInfo {
            id: w.id.clone(),
            author: w.author.clone(),
            title: w.title.clone(),
            levels: w.levels.clone(),
            units: w.units.len() as u32,
            words,
            offset: start,
            len: body.len() as u64 - start,
        });
    }
    let an_start = body.len() as u64;
    for (lemma, tag) in analyses {
        body.extend_from_slice(format!("{lemma}\t{tag}\n").as_bytes());
    }
    let mut index = Index {
        works: infos,
        analyses: (an_start, body.len() as u64 - an_start),
    };
    // Offsets in the index count from the end of the header; make them
    // absolute once the header's length is known. Its length depends on
    // the offsets' digits, so settle it by iterating.
    let mut base = 0u64;
    loop {
        let json = serde_json::to_vec(&index).map_err(io::Error::other)?;
        let header = MAGIC.len() as u64 + 4 + json.len() as u64;
        if header == base {
            let mut f = File::create(path)?;
            f.write_all(MAGIC)?;
            f.write_all(&(json.len() as u32).to_le_bytes())?;
            f.write_all(&json)?;
            f.write_all(&body)?;
            return Ok(());
        }
        for w in &mut index.works {
            w.offset = w.offset - base + header;
        }
        index.analyses.0 = index.analyses.0 - base + header;
        base = header;
    }
}

struct Library {
    path: PathBuf,
    index: Index,
    /// The analyses section and the start of each line in it.
    analyses: OnceLock<Result<(String, Vec<u32>), String>>,
}

static LIBRARY: OnceLock<Result<Library, String>> = OnceLock::new();

fn library_path() -> PathBuf {
    std::env::var_os("EPOS_LIBRARY")
        .map(PathBuf::from)
        .unwrap_or_else(|| epos_morph::grammar_root().join("build/library.bin"))
}

fn read_at(path: &Path, offset: u64, len: u64) -> Result<Vec<u8>, String> {
    let mut f = File::open(path).map_err(|e| format!("cannot open the library: {e}"))?;
    f.seek(SeekFrom::Start(offset))
        .map_err(|e| format!("library: {e}"))?;
    let mut buf = vec![0; len as usize];
    f.read_exact(&mut buf)
        .map_err(|e| format!("library: {e}"))?;
    Ok(buf)
}

fn open(path: PathBuf) -> Result<Library, String> {
    let head = read_at(&path, 0, 12)?;
    if &head[..8] != MAGIC {
        return Err("library: not a library file".into());
    }
    let n = u32::from_le_bytes(head[8..12].try_into().unwrap());
    let json = read_at(&path, 12, u64::from(n))?;
    let index: Index = serde_json::from_slice(&json).map_err(|e| format!("library: {e}"))?;
    Ok(Library {
        path,
        index,
        analyses: OnceLock::new(),
    })
}

fn library() -> Result<&'static Library, String> {
    LIBRARY
        .get_or_init(|| open(library_path()))
        .as_ref()
        .map_err(Clone::clone)
}

impl Library {
    fn analyses(&self) -> Result<&(String, Vec<u32>), String> {
        self.analyses
            .get_or_init(|| {
                let (o, n) = self.index.analyses;
                let text = String::from_utf8(read_at(&self.path, o, n)?)
                    .map_err(|_| "library: bad analyses".to_string())?;
                let mut starts = vec![0u32];
                starts.extend(
                    text.match_indices('\n')
                        .map(|(i, _)| i as u32 + 1)
                        .filter(|&i| (i as usize) < text.len()),
                );
                Ok((text, starts))
            })
            .as_ref()
            .map_err(Clone::clone)
    }

    fn analysis(&self, id: u32) -> Result<Option<(&str, &str)>, String> {
        if id == 0 {
            return Ok(None);
        }
        let (text, starts) = self.analyses()?;
        let Some(&s) = starts.get(id as usize - 1) else {
            return Ok(None);
        };
        let line = text[s as usize..].split('\n').next().unwrap_or("");
        Ok(line.split_once('\t'))
    }
}

/// `library`: the works, in library order.
pub fn works() -> Result<Value, String> {
    let lib = library()?;
    let works: Vec<Value> = lib
        .index
        .works
        .iter()
        .map(|w| {
            json!({"id": w.id, "author": w.author, "title": w.title,
                   "levels": w.levels, "units": w.units, "words": w.words})
        })
        .collect();
    Ok(json!({ "works": works }))
}

/// The work's section, or an error naming it.
fn section(lib: &'static Library, work: &str) -> Result<(&'static WorkInfo, Vec<u8>), String> {
    let w = lib
        .index
        .works
        .iter()
        .find(|w| w.id == work)
        .ok_or_else(|| format!("no work \"{work}\""))?;
    Ok((w, read_at(&lib.path, w.offset, w.len)?))
}

/// `contents`: every unit's citation, in order, for the go-to list.
pub fn contents(work: &str) -> Result<Value, String> {
    let lib = library()?;
    let (w, buf) = section(lib, work)?;
    let mut c = Cursor { b: &buf, i: 0 };
    let n = c.varint()? as usize;
    let mut refs = Vec::with_capacity(n);
    for _ in 0..n {
        refs.push(c.str()?);
        c.str()?;
        for _ in 0..c.varint()? {
            c.varint()?;
            c.str()?;
            c.str()?;
        }
        for _ in 0..c.varint()? {
            c.varint()?;
        }
    }
    Ok(json!({"work": w.id, "levels": w.levels, "refs": refs}))
}

/// `read`: units `from`.. of a work: at most `count`, and no more once
/// `MAX_WORDS` words are in (always at least one unit); `next` is where the
/// following page starts, if any. Each unit has its
/// citation, text, marks and words; a word gives its place in the text (in
/// UTF-16 code units, as the app's strings count) and its lemma and tag.
pub fn read(work: &str, from: usize, count: usize) -> Result<Value, String> {
    let lib = library()?;
    let (w, buf) = section(lib, work)?;
    let mut c = Cursor { b: &buf, i: 0 };
    let n = c.varint()? as usize;
    let end = n.min(from.saturating_add(count.min(MAX_UNITS)));
    let mut units = Vec::new();
    let mut words = 0;
    let mut next = None;
    for k in 0..end {
        if k >= from && words >= MAX_WORDS {
            next = Some(k);
            break;
        }
        let reference = c.str()?;
        let text = c.str()?;
        let nm = c.varint()? as usize;
        let mut marks = Vec::with_capacity(nm);
        for _ in 0..nm {
            let at = c.varint()? as usize;
            let kind = c.str()?;
            let label = c.str()?;
            marks.push((at, kind, label));
        }
        let na = c.varint()? as usize;
        let mut ids = Vec::with_capacity(na);
        for _ in 0..na {
            ids.push(c.varint()? as u32);
        }
        if k < from {
            continue;
        }
        words += ids.len();
        units.push(unit(lib, reference, text, &marks, &ids)?);
    }
    if next.is_none() && end < n {
        next = Some(end);
    }
    Ok(json!({"work": w.id, "units": units, "total": n, "from": from, "next": next}))
}

fn unit(
    lib: &Library,
    reference: &str,
    text: &str,
    marks: &[(usize, &str, &str)],
    ids: &[u32],
) -> Result<Value, String> {
    // UTF-16 offset of each byte offset that starts a character, and of
    // each character index (for marks).
    let mut u16_at_byte = vec![0u32; text.len() + 1];
    let mut u16_at_char = Vec::with_capacity(text.len() + 1);
    let mut u = 0u32;
    for (b, ch) in text.char_indices() {
        u16_at_byte[b] = u;
        u16_at_char.push(u);
        u += ch.len_utf16() as u32;
    }
    u16_at_byte[text.len()] = u;
    u16_at_char.push(u);
    let mut words = Vec::with_capacity(ids.len());
    let mut next = ids.iter();
    for t in tokenize(text) {
        if !t.text.chars().next().is_some_and(char::is_alphabetic) {
            continue;
        }
        let Some(&id) = next.next() else { break };
        let start = u16_at_byte[t.start];
        let len = u16_at_byte[t.end] - start;
        let mut wv = json!({"at": start, "len": len});
        if let Some((lemma, tag)) = lib.analysis(id)? {
            wv["lemma"] = json!(lemma);
            wv["tag"] = json!(tag);
        }
        words.push(wv);
    }
    let marks: Vec<Value> = marks
        .iter()
        .map(|(at, kind, label)| {
            let at = u16_at_char[(*at).min(u16_at_char.len() - 1)];
            json!({"at": at, "kind": kind, "label": label})
        })
        .collect();
    Ok(json!({"ref": reference, "text": text, "marks": marks, "words": words}))
}

/// A unit as `scan` gives it: its work, index and citation, its text, and
/// each word's byte span in the text with its lemma and tag.
pub struct ScannedUnit<'a> {
    pub work: &'a WorkInfo,
    pub index: usize,
    pub reference: &'a str,
    pub text: &'a str,
    pub words: Vec<(usize, usize, &'a str, &'a str)>,
}

/// Every unit of the library file at `path`, in library order (for build
/// tools such as `examples/lessons.rs`).
pub fn scan(path: &Path, mut f: impl FnMut(&ScannedUnit)) -> Result<(), String> {
    let lib = open(path.to_path_buf())?;
    for w in &lib.index.works {
        let buf = read_at(&lib.path, w.offset, w.len)?;
        let mut c = Cursor { b: &buf, i: 0 };
        let n = c.varint()? as usize;
        for k in 0..n {
            let reference = c.str()?;
            let text = c.str()?;
            for _ in 0..c.varint()? {
                c.varint()?;
                c.str()?;
                c.str()?;
            }
            let na = c.varint()? as usize;
            let mut ids = Vec::with_capacity(na);
            for _ in 0..na {
                ids.push(c.varint()? as u32);
            }
            let mut words = Vec::with_capacity(na);
            let mut next = ids.iter();
            for t in tokenize(text) {
                if !t.text.chars().next().is_some_and(char::is_alphabetic) {
                    continue;
                }
                let Some(&id) = next.next() else { break };
                let (lemma, tag) = lib.analysis(id)?.unwrap_or(("", ""));
                words.push((t.start, t.end, lemma, tag));
            }
            f(&ScannedUnit {
                work: w,
                index: k,
                reference,
                text,
                words,
            });
        }
    }
    Ok(())
}
