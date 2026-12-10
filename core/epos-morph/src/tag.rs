//! Morphological tags, stored in the 9-position AGLDT format
//! (pos, person, number, tense, mood, voice, gender, case, degree) so that
//! analyses compare directly with the treebanks, and rendered readably
//! (`aor.ind.act.3sg`, `gen.sg.m`) for people.

use std::fmt;

pub const POS: usize = 0;
pub const PERSON: usize = 1;
pub const NUMBER: usize = 2;
pub const TENSE: usize = 3;
pub const MOOD: usize = 4;
pub const VOICE: usize = 5;
pub const GENDER: usize = 6;
pub const CASE: usize = 7;
pub const DEGREE: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Tag(pub [u8; 9]);

impl Tag {
    pub fn new(pos: u8) -> Tag {
        let mut t = [b'-'; 9];
        t[POS] = pos;
        Tag(t)
    }

    pub fn parse(s: &str) -> Option<Tag> {
        let b = s.as_bytes();
        (b.len() == 9 && b.is_ascii()).then(|| {
            let mut t = [0u8; 9];
            t.copy_from_slice(b);
            Tag(t)
        })
    }

    pub fn with(mut self, i: usize, c: u8) -> Tag {
        self.0[i] = c;
        self
    }

    pub fn get(&self, i: usize) -> u8 {
        self.0[i]
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).unwrap_or("?????????")
    }

    /// Fill person/number/gender/case from a cell key such as `1sg`,
    /// `nom.pl` or `m.gen.du`. `-` is the key of a cell with none (infinitive).
    pub fn cell(mut self, key: &str) -> Option<Tag> {
        if key == "-" {
            return Some(self);
        }
        for part in key.split('.') {
            match part {
                "1sg" | "2sg" | "3sg" | "1du" | "2du" | "3du" | "1pl" | "2pl" | "3pl" => {
                    let b = part.as_bytes();
                    self.0[PERSON] = b[0];
                    self.0[NUMBER] = b[1];
                }
                "sg" => self.0[NUMBER] = b's',
                "du" => self.0[NUMBER] = b'd',
                "pl" => self.0[NUMBER] = b'p',
                "nom" => self.0[CASE] = b'n',
                "gen" => self.0[CASE] = b'g',
                "dat" => self.0[CASE] = b'd',
                "acc" => self.0[CASE] = b'a',
                "voc" => self.0[CASE] = b'v',
                "m" => self.0[GENDER] = b'm',
                "f" => self.0[GENDER] = b'f',
                "n" => self.0[GENDER] = b'n',
                _ => return None,
            }
        }
        Some(self)
    }

    /// Build a tag from Wiktionary (Wiktextract) tag words.
    pub fn from_wikt(pos: u8, tense: u8, tags: &[String]) -> Tag {
        let mut t = Tag::new(pos);
        if pos == b'v' {
            t.0[TENSE] = tense;
        }
        let has = |w: &str| tags.iter().any(|x| x == w);
        for w in tags {
            match w.as_str() {
                "first-person" => t.0[PERSON] = b'1',
                "second-person" => t.0[PERSON] = b'2',
                "third-person" => t.0[PERSON] = b'3',
                "singular" => t.0[NUMBER] = b's',
                "dual" => t.0[NUMBER] = b'd',
                "plural" => t.0[NUMBER] = b'p',
                "indicative" => t.0[MOOD] = b'i',
                "subjunctive" => t.0[MOOD] = b's',
                "optative" => t.0[MOOD] = b'o',
                "imperative" => t.0[MOOD] = b'm',
                "infinitive" => t.0[MOOD] = b'n',
                "participle" => t.0[MOOD] = b'p',
                "masculine" => t.0[GENDER] = b'm',
                "feminine" => t.0[GENDER] = b'f',
                "neuter" => t.0[GENDER] = b'n',
                "nominative" => t.0[CASE] = b'n',
                "genitive" => t.0[CASE] = b'g',
                "dative" => t.0[CASE] = b'd',
                "accusative" => t.0[CASE] = b'a',
                "vocative" => t.0[CASE] = b'v',
                "comparative" => t.0[DEGREE] = b'c',
                "superlative" => t.0[DEGREE] = b's',
                _ => {}
            }
        }
        if pos == b'v' {
            t.0[VOICE] = match (has("active"), has("middle"), has("passive")) {
                (true, _, _) => b'a',
                (_, true, true) => b'e',
                (_, true, false) => b'm',
                (_, false, true) => b'p',
                _ => b'-',
            };
        }
        if t.0[MOOD] == b'p' && t.0[CASE] == b'-' {
            t.0[CASE] = b'n';
            t.0[NUMBER] = b's';
        }
        t
    }

    /// Does this analysis agree with a gold treebank tag? Medio-passive
    /// (`e`) matches middle or passive; positions the gold leaves blank
    /// are not compared; nominal parts of speech are interchangeable for
    /// substantivised adjectives, and the uninflected classes (adverb,
    /// particle, conjunction) for words the treebanks classify differently
    /// (καί, δέ: adverb in Gorman's trees). Personal pronouns carry no
    /// gender or person here; the treebanks add them from context.
    pub fn matches_gold(&self, gold: &Tag) -> bool {
        const UNINFLECTED: &[u8] = b"dgc";
        for i in 0..9 {
            let (a, g) = (self.0[i], gold.0[i]);
            if g == b'-' || g == b'_' || a == g {
                continue;
            }
            let ok = match i {
                POS => {
                    matches!(
                        (a, g),
                        (b'a', b'n') | (b'n', b'a') | (b'p', b'a') | (b'a', b'p')
                    ) || UNINFLECTED.contains(&a) && UNINFLECTED.contains(&g)
                }
                PERSON | GENDER => a == b'-' && self.0[POS] == b'p',
                VOICE => a == b'e' && matches!(g, b'm' | b'p'),
                _ => false,
            };
            if !ok {
                return false;
            }
        }
        true
    }

    pub fn readable(&self) -> String {
        let t = &self.0;
        let pos = match t[POS] {
            b'v' => "verb",
            b'n' => "noun",
            b'a' => "adj",
            b'p' => "pron",
            b'l' => "article",
            b'd' => "adv",
            b'r' => "prep",
            b'c' => "conj",
            b'g' => "particle",
            b'i' => "interj",
            b'm' => "num",
            _ => "?",
        };
        let mut parts: Vec<String> = Vec::new();
        if t[TENSE] != b'-' {
            parts.push(
                match t[TENSE] {
                    b'p' => "pres",
                    b'i' => "impf",
                    b'f' => "fut",
                    b'a' => "aor",
                    b'r' => "perf",
                    b'l' => "plup",
                    b't' => "futperf",
                    _ => "?",
                }
                .into(),
            );
        }
        if t[MOOD] != b'-' {
            parts.push(
                match t[MOOD] {
                    b'i' => "ind",
                    b's' => "subj",
                    b'o' => "opt",
                    b'm' => "imp",
                    b'n' => "inf",
                    b'p' => "part",
                    _ => "?",
                }
                .into(),
            );
        }
        if t[VOICE] != b'-' {
            parts.push(
                match t[VOICE] {
                    b'a' => "act",
                    b'm' => "mid",
                    b'p' => "pass",
                    b'e' => "mp",
                    _ => "?",
                }
                .into(),
            );
        }
        let num = match t[NUMBER] {
            b's' => "sg",
            b'd' => "du",
            b'p' => "pl",
            _ => "",
        };
        if t[PERSON] != b'-' {
            parts.push(format!("{}{}", t[PERSON] as char, num));
        } else {
            if t[DEGREE] == b'c' {
                parts.push("comp".into());
            } else if t[DEGREE] == b's' {
                parts.push("sup".into());
            }
            if t[CASE] != b'-' {
                let case = match t[CASE] {
                    b'n' => "nom",
                    b'g' => "gen",
                    b'd' => "dat",
                    b'a' => "acc",
                    b'v' => "voc",
                    _ => "?",
                };
                parts.push(case.into());
            }
            if !num.is_empty() {
                parts.push(num.into());
            }
            if t[GENDER] != b'-' {
                parts.push((t[GENDER] as char).to_string());
            }
        }
        if parts.is_empty() {
            pos.to_string()
        } else if t[POS] == b'v' {
            parts.join(".")
        } else {
            format!("{pos} {}", parts.join("."))
        }
    }
}

impl fmt::Debug for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.readable())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readable_forms() {
        let t = Tag::parse("v3saia---").unwrap();
        assert_eq!(t.readable(), "aor.ind.act.3sg");
        let n = Tag::parse("n-s---mg-").unwrap();
        assert_eq!(n.readable(), "noun gen.sg.m");
    }

    #[test]
    fn gold_matching() {
        let ours = Tag::parse("v1spie---").unwrap();
        assert!(ours.matches_gold(&Tag::parse("v1spim---").unwrap()));
        assert!(ours.matches_gold(&Tag::parse("v1spip---").unwrap()));
        assert!(!ours.matches_gold(&Tag::parse("v1spia---").unwrap()));
    }

    #[test]
    fn cells() {
        let t = Tag::new(b'a').cell("f.gen.pl").unwrap();
        assert_eq!(t.as_str(), "a-p---fg-");
    }
}
