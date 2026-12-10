//! Treebank sentences as written by `tools/eval/treebank.py`
//! (`id form lemma postag head relation`, blank line between sentences).

use epos_morph::Tag;

#[derive(Clone, Debug)]
pub struct Gold {
    pub form: String,
    pub lemma: String,
    pub tag: Tag,
    pub head: usize,
    pub rel: String,
}

pub struct Sentence {
    pub id: String,
    pub tokens: Vec<Gold>,
}

pub fn read(text: &str) -> Vec<Sentence> {
    let mut out = Vec::new();
    for block in text.split("\n\n") {
        let mut id = String::new();
        let mut tokens = Vec::new();
        for line in block.lines() {
            if let Some(c) = line.strip_prefix("# ") {
                id = c.to_string();
                continue;
            }
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() < 6 {
                continue;
            }
            tokens.push(Gold {
                form: c[1].to_string(),
                lemma: c[2].to_string(),
                tag: Tag::parse(c[3]).unwrap_or(Tag::new(b'-')),
                head: c[4].parse().unwrap_or(0),
                rel: c[5].to_string(),
            });
        }
        if !tokens.is_empty() {
            out.push(Sentence { id, tokens });
        }
    }
    out
}

pub fn is_punct(g: &Gold) -> bool {
    g.tag.get(0) == b'u' || g.form.chars().all(|c| !c.is_alphabetic())
}
