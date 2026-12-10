//! Averaged perceptron over hashed features. Features are hashed to `u64`
//! (FNV-1a over their parts), so a model is a map from hash to weight.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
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
        let mut w = IdMap::default();
        for (k, x) in &self.w {
            let total = x.total + f64::from(x.w) * f64::from(self.t - x.ts);
            let avg = (total / t) as f32;
            if avg.abs() > 1e-4 {
                w.insert(*k, avg);
            }
        }
        Model { w }
    }
}

#[derive(Default)]
pub struct Model {
    w: IdMap<f32>,
}

impl Model {
    pub fn score(&self, feats: &[u64]) -> f32 {
        feats
            .iter()
            .map(|f| self.w.get(f).copied().unwrap_or(0.0))
            .sum()
    }

    pub fn len(&self) -> usize {
        self.w.len()
    }

    pub fn is_empty(&self) -> bool {
        self.w.is_empty()
    }

    /// Weights are stored as (key, f32) pairs, sorted by key.
    pub fn write(&self, out: &mut impl Write) -> io::Result<()> {
        let mut keys: Vec<(&u64, &f32)> = self.w.iter().collect();
        keys.sort_unstable_by_key(|(k, _)| **k);
        out.write_all(&(keys.len() as u64).to_le_bytes())?;
        for (k, v) in keys {
            out.write_all(&k.to_le_bytes())?;
            out.write_all(&v.to_le_bytes())?;
        }
        Ok(())
    }

    pub fn read(inp: &mut impl Read) -> io::Result<Model> {
        let mut b8 = [0u8; 8];
        let mut b4 = [0u8; 4];
        inp.read_exact(&mut b8)?;
        let n = u64::from_le_bytes(b8) as usize;
        let mut w = IdMap::default();
        w.reserve(n);
        for _ in 0..n {
            inp.read_exact(&mut b8)?;
            inp.read_exact(&mut b4)?;
            w.insert(u64::from_le_bytes(b8), f32::from_le_bytes(b4));
        }
        Ok(Model { w })
    }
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
