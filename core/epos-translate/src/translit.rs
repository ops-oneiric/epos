//! Latinised transliteration for names with no English gloss
//! (Θουκυδίδης → Thucydides, Κῦρος → Cyrus), following the conventions of
//! English translations of the classics.

use unicode_normalization::UnicodeNormalization;

pub fn latin(word: &str) -> String {
    let lower: String = word.chars().flat_map(char::to_lowercase).collect();
    let rough = lower
        .chars()
        .next()
        .is_some_and(|c| c.to_string().nfd().any(|m| m == '\u{0314}'));
    let plain: String = lower
        .nfd()
        .filter(|c| !('\u{0300}'..='\u{036F}').contains(c))
        .map(|c| if c == 'ς' { 'σ' } else { c })
        .collect();
    let mut s = plain.clone();
    // Latin endings for common name types.
    for (gr, la) in [
        ("ος", "us"),
        ("ον", "um"),
        ("ης", "es"),
        ("ας", "as"),
        ("ευς", "eus"),
    ] {
        let g = gr.replace('ς', "σ");
        if let Some(stem) = plain.strip_suffix(&g) {
            s = format!("{stem}\u{1}{la}");
            break;
        }
    }
    let mut out = String::new();
    if rough {
        out.push('h');
    }
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        let two = |a: char, b: char| c == a && next == Some(b);
        let (piece, step) = if c == '\u{1}' {
            ("", 1)
        } else if two('α', 'ι') {
            ("ae", 2)
        } else if two('ο', 'ι') {
            ("oe", 2)
        } else if two('ο', 'υ') {
            ("u", 2)
        } else if two('ε', 'ι') {
            ("i", 2)
        } else if two('α', 'υ') {
            ("au", 2)
        } else if two('ε', 'υ') {
            ("eu", 2)
        } else if two('γ', 'γ') {
            ("ng", 2)
        } else if two('γ', 'κ') {
            ("nc", 2)
        } else {
            let p = match c {
                'α' => "a",
                'β' => "b",
                'γ' => "g",
                'δ' => "d",
                'ε' => "e",
                'ζ' => "z",
                'η' => "e",
                'θ' => "th",
                'ι' => "i",
                'κ' => "c",
                'λ' => "l",
                'μ' => "m",
                'ν' => "n",
                'ξ' => "x",
                'ο' => "o",
                'π' => "p",
                'ρ' => {
                    if i == 0 {
                        "rh"
                    } else {
                        "r"
                    }
                }
                'σ' => "s",
                'τ' => "t",
                'υ' => "y",
                'φ' => "ph",
                'χ' => "ch",
                'ψ' => "ps",
                'ω' => "o",
                c if c.is_ascii_alphabetic() => {
                    out.push(c);
                    ""
                }
                _ => "",
            };
            (p, 1)
        };
        out.push_str(piece);
        i += step;
    }
    let mut c = out.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => out,
    }
}

#[cfg(test)]
mod tests {
    use super::latin;

    #[test]
    fn names() {
        assert_eq!(latin("Θουκυδίδης"), "Thucydides");
        assert_eq!(latin("Κῦρος"), "Cyrus");
        assert_eq!(latin("Σωκράτης"), "Socrates");
        assert_eq!(latin("Ἡρόδοτος"), "Herodotus");
    }
}
