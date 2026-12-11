//! Averaged perceptron over hashed features. Features are hashed to `u64`
//! (FNV-1a over their parts), so a model is a map from hash to weight.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::Arc;

use epos_morph::store::Bytes;
use std::io::{self, Read, Write};

/// Keys are already hashes: pass them through.
#[derive(Default)]
pub struct IdHasher(u64);

impl Hasher for IdHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, _: &[u8]) {
        unreachable!("IdHasher hashes u64 keys only")
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = n;
    }
}

pub type IdMap<V> = HashMap<u64, V, BuildHasherDefault<IdHasher>>;

/// Hash the parts of a feature: a template number and its values.
pub fn feat(template: u8, parts: &[&[u8]]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ u64::from(template);
    h = h.wrapping_mul(0x100_0000_01b3);
    for p in parts {
        for &b in *p {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x100_0000_01b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

/// Combine a feature with a class (for multiclass models).
pub fn with_class(f: u64, class: u32) -> u64 {
    (f ^ (u64::from(class) + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15)).rotate_left(17)
}

#[derive(Default, Clone, Copy)]
struct W {
    w: f32,
    total: f64,
    ts: u32,
}

/// Weights while training, with the running sums averaging needs.
#[derive(Default)]
pub struct Trainer {
    w: IdMap<W>,
    t: u32,
}

impl Trainer {
    pub fn score(&self, feats: &[u64]) -> f32 {
        feats
            .iter()
            .map(|f| self.w.get(f).map_or(0.0, |x| x.w))
            .sum()
    }

    /// One training instance done (advance the clock).
    pub fn tick(&mut self) {
        self.t += 1;
    }

    pub fn update(&mut self, feats: &[u64], delta: f32) {
        let t = self.t;
        for f in feats {
            let x = self.w.entry(*f).or_default();
            x.total += f64::from(x.w) * f64::from(t - x.ts);
            x.ts = t;
            x.w += delta;
        }
    }

    /// The averaged model, dropping weights that average to (near) zero.
    pub fn average(&self) -> Model {
        let t = f64::from(self.t.max(1));
        let floor: f32 = std::env::var("EPOS_PRUNE")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1e-4);
        let mut w: Vec<(u64, f32)> = Vec::new();
        for (k, x) in &self.w {
            let total = x.total + f64::from(x.w) * f64::from(self.t - x.ts);
            let avg = (total / t) as f32;
            if avg.abs() > floor {
                w.push((*k, avg));
            }
        }
        Model::from_pairs(w)
    }
}

/// A trained model: (feature, weight) records sorted by feature, read in
/// place (from a memory-mapped file or a buffer) by binary search, so
/// loading costs nothing and the weights stay out of the heap.
///
/// A record is 6 bytes: the feature hash folded to 32 bits and the weight
/// as a bfloat16 (the top half of an f32). With a few million features a
/// folded hash meets another feature's about once in a thousand lookups,
/// and bfloat16 keeps three significant digits: neither moves accuracy,
/// and the model is half the size of 64-bit keys with f32 weights.
pub struct Model {
    bytes: Arc<Bytes>,
    off: usize,
    n: usize,
}

const REC: usize = 6;

fn key32(f: u64) -> u32 {
    (f ^ (f >> 32)) as u32
}

fn to_bf16(x: f32) -> u16 {
    let b = x.to_bits();
    // round to nearest even
    (b.wrapping_add(0x7FFF + ((b >> 16) & 1)) >> 16) as u16
}

fn from_bf16(h: u16) -> f32 {
    f32::from_bits(u32::from(h) << 16)
}

impl Default for Model {
    fn default() -> Self {
        Model::from_pairs(Vec::new())
    }
}

impl Model {
    fn from_pairs(pairs: Vec<(u64, f32)>) -> Model {
        let mut folded: Vec<(u32, f32)> = pairs.into_iter().map(|(k, v)| (key32(k), v)).collect();
        folded.sort_unstable_by_key(|(k, _)| *k);
        // Two features that fold to one key share its weight.
        let mut merged: Vec<(u32, f32)> = Vec::with_capacity(folded.len());
        for (k, v) in folded {
            match merged.last_mut() {
                Some(last) if last.0 == k => last.1 += v,
                _ => merged.push((k, v)),
            }
        }
        let mut buf = Vec::with_capacity(merged.len() * REC);
        for (k, v) in &merged {
            buf.extend_from_slice(&k.to_le_bytes());
            buf.extend_from_slice(&to_bf16(*v).to_le_bytes());
        }
        Model {
            bytes: Arc::new(Bytes::Owned(buf)),
            off: 0,
            n: merged.len(),
        }
    }

    fn records(&self) -> &[u8] {
        &AsRef::<[u8]>::as_ref(&*self.bytes)[self.off..self.off + self.n * REC]
    }

    fn get(&self, f: u64) -> f32 {
        let f = key32(f);
        let r = self.records();
        let key = |i: usize| u32::from_le_bytes(r[i * REC..i * REC + 4].try_into().unwrap());
        let (mut lo, mut hi) = (0, self.n);
        while lo < hi {
            let mid = (lo + hi) / 2;
            match key(mid).cmp(&f) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => {
                    let o = mid * REC + 4;
                    return from_bf16(u16::from_le_bytes([r[o], r[o + 1]]));
                }
            }
        }
        0.0
    }

    pub fn score(&self, feats: &[u64]) -> f32 {
        feats.iter().map(|&f| self.get(f)).sum()
    }

    pub fn len(&self) -> usize {
        self.n
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// Weights are stored as a count, then (u32 key, bf16) pairs sorted by key.
    pub fn write(&self, out: &mut impl Write) -> io::Result<()> {
        out.write_all(&(self.n as u64).to_le_bytes())?;
        out.write_all(self.records())
    }

    pub fn read(inp: &mut impl Read) -> io::Result<Model> {
        let mut b8 = [0u8; 8];
        inp.read_exact(&mut b8)?;
        let n = u64::from_le_bytes(b8) as usize;
        let mut buf = vec![0u8; n * REC];
        inp.read_exact(&mut buf)?;
        Ok(Model {
            bytes: Arc::new(Bytes::Owned(buf)),
            off: 0,
            n,
        })
    }

    /// A model inside a mapped file, at `*at`; advances `*at` past it.
    pub fn in_place(bytes: &Arc<Bytes>, at: &mut usize) -> io::Result<Model> {
        let b = AsRef::<[u8]>::as_ref(&**bytes);
        let head = b
            .get(*at..*at + 8)
            .ok_or_else(|| io::Error::other("truncated model"))?;
        let n = u64::from_le_bytes(head.try_into().unwrap()) as usize;
        let off = *at + 8;
        if off + n * REC > b.len() {
            return Err(io::Error::other("truncated model"));
        }
        *at = off + n * REC;
        Ok(Model {
            bytes: bytes.clone(),
            off,
            n,
        })
    }
}

/// Map a model file into memory.
pub fn map_file(path: &std::path::Path) -> io::Result<Arc<Bytes>> {
    let file = std::fs::File::open(path)?;
    // SAFETY: model files are read-only assets, replaced by rename, never
    // written in place.
    let map = unsafe { memmap2::Mmap::map(&file)? };
    Ok(Arc::new(Bytes::Mapped(map)))
}

/// Anything that scores feature lists: a trainer while training, a model after.
pub trait Scorer {
    fn score(&self, feats: &[u64]) -> f32;
}

impl Scorer for Trainer {
    fn score(&self, feats: &[u64]) -> f32 {
        Trainer::score(self, feats)
    }
}

impl Scorer for Model {
    fn score(&self, feats: &[u64]) -> f32 {
        Model::score(self, feats)
    }
}
