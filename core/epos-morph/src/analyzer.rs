//! Analysis by lookup: every generated form is indexed under its folded key
//! (no diacritics) in a minimal finite-state map, so analysis is a single
//! FST lookup. Matches whose diacritics also agree exactly rank first.

use std::collections::BTreeMap;

use fst::Map;

use crate::greek::{fold, normalize_input};
use crate::paradigm::Form;

pub struct Analyzer {
    forms: Vec<Form>,
    buckets: Vec<Vec<u32>>,
    map: Map<Vec<u8>>,
}

#[derive(Debug)]
pub struct Hit<'a> {
    pub form: &'a Form,
    /// True when the input's accents, breathings and iota subscripts match.
    pub exact: bool,
}

impl Analyzer {
    pub fn build(forms: Vec<Form>) -> Self {
        let mut keyed: BTreeMap<String, Vec<u32>> = BTreeMap::new();
        for (i, f) in forms.iter().enumerate() {
            keyed.entry(fold(&f.surface)).or_default().push(i as u32);
        }
        let mut buckets = Vec::with_capacity(keyed.len());
        let map = Map::from_iter(keyed.into_iter().map(|(k, v)| {
            buckets.push(v);
            (k, (buckets.len() - 1) as u64)
        }))
        .expect("keys are sorted and unique");
        Analyzer {
            forms,
            buckets,
            map,
        }
    }

    pub fn analyze(&self, word: &str) -> Vec<Hit<'_>> {
        let input = normalize_input(word);
        let Some(b) = self.map.get(fold(&input)) else {
            return Vec::new();
        };
        let mut hits: Vec<Hit> = self.buckets[b as usize]
            .iter()
            .map(|&i| {
                let form = &self.forms[i as usize];
                Hit {
                    exact: normalize_input(&form.surface) == input,
                    form,
                }
            })
            .collect();
        hits.sort_by_key(|h| !h.exact);
        hits
    }

    pub fn forms(&self) -> &[Form] {
        &self.forms
    }

    pub fn key_count(&self) -> usize {
        self.map.len()
    }

    pub fn fst_bytes(&self) -> usize {
        self.map.as_fst().as_bytes().len()
    }
}
