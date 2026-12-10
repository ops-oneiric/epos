//! L0: normalisation and tokenisation (PLAN §9.1). Words keep their
//! elision mark (the analyzer restores the elided vowel); punctuation marks
//! are tokens of their own. The Greek question mark (U+037E) and ano
//! teleia (U+0387) are normalised to `;` and `·`.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub text: String,
    /// Byte offsets in the normalised input.
    pub start: usize,
    pub end: usize,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

pub const ELISION: &[char] = &['\'', '’', 'ʼ', '᾽', '᾿', '\u{02BC}'];

pub fn normalise(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    s.nfc()
        .map(|c| match c {
            '\u{037E}' => ';',
            '\u{0387}' => '·',
            c => c,
        })
        .collect()
}

fn word_char(c: char) -> bool {
    c.is_alphabetic() || ('\u{0300}'..='\u{036F}').contains(&c)
}

pub fn tokenize(s: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut chars = s.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if c.is_whitespace() {
            continue;
        }
        if word_char(c) {
            let mut end = i + c.len_utf8();
            while let Some(&(j, d)) = chars.peek() {
                if word_char(d) {
                    end = j + d.len_utf8();
                    chars.next();
                } else if ELISION.contains(&d) {
                    end = j + d.len_utf8();
                    chars.next();
                    break;
                } else {
                    break;
                }
            }
            out.push(Token {
                text: s[i..end].to_string(),
                start: i,
                end,
            });
        } else {
            let end = i + c.len_utf8();
            out.push(Token {
                text: s[i..end].to_string(),
                start: i,
                end,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits() {
        let t: Vec<String> = tokenize(&normalise("ὁ ἀνὴρ τὸν παῖδα ἔλυσεν, δι’ ἀνάγκην;"))
            .into_iter()
            .map(|t| t.text)
            .collect();
        assert_eq!(
            t,
            [
                "ὁ",
                "ἀνὴρ",
                "τὸν",
                "παῖδα",
                "ἔλυσεν",
                ",",
                "δι’",
                "ἀνάγκην",
                ";"
            ]
        );
    }
}
