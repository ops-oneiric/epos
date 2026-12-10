//! Sound rules: Attic vowel contraction, consonant sandhi at morpheme
//! boundaries (dative plural -σι, perfect middle endings) and the
//! lengthening of a contract stem's final vowel.

use crate::greek::{nuclei, Acc, Nuc, Seg, Word, V};

fn mk(v: V, isub: bool, spurious: bool) -> Nuc {
    let mut n = Nuc::new(v);
    n.long = true;
    n.isub = isub;
    n.spurious = spurious;
    n
}

/// Attic contraction of two adjacent vowels (Smyth §§48–59).
fn contract_pair(a: Nuc, b: Nuc) -> Option<Nuc> {
    use V::*;
    if a.v.is_diphthong() || a.isub {
        return None;
    }
    Some(match (a.v, b.v) {
        (A, A) | (A, E) => mk(A, false, false),
        (A, H) => mk(A, b.isub, false),
        (A, EI) => mk(A, !b.spurious, false),
        (A, AI) => mk(A, true, false),
        (A, OI) => mk(W, true, false),
        (A, O) | (A, OU) => mk(W, false, false),
        (A, W) => mk(W, b.isub, false),
        (E, A) => mk(H, false, false),
        (E, E) => mk(EI, false, true),
        (E, EI) => mk(EI, false, b.spurious),
        (E, H) => mk(H, b.isub, false),
        (E, AI) => mk(H, true, false),
        (E, O) => mk(OU, false, true),
        (E, OU) => mk(OU, false, b.spurious),
        (E, OI) => mk(OI, false, false),
        (E, W) => mk(W, b.isub, false),
        (H, E) | (H, H) => mk(H, b.isub, false),
        (H, EI) => mk(H, !b.spurious, false),
        (H, AI) => mk(H, true, false),
        (H, O) | (H, OU) | (H, W) => mk(W, b.isub, false),
        (H, OI) => mk(W, true, false),
        (O, E) | (O, O) => mk(OU, false, true),
        (O, EI) if b.spurious => mk(OU, false, true),
        (O, EI) => mk(OI, false, false),
        (O, H) if b.isub => mk(OI, false, false),
        (O, H) | (O, W) => mk(W, false, false),
        (O, OU) => mk(OU, false, b.spurious),
        (O, OI) => mk(OI, false, false),
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContractMode {
    All,
    /// Monosyllabic ε-stems (πλέω, δέω): only ε + ε/ει contract.
    Mono,
}

/// Contract every pair of adjacent vowels, left to right, carrying the
/// accent across: if the first vowel was accented the result takes the
/// circumflex; otherwise it keeps the second vowel's accent.
pub fn contract(w: &mut Word, mode: ContractMode) {
    contract_from(w, 0, mode)
}

/// As [`contract`], but only for vowel pairs starting at or after segment
/// `start`: the stem-final contract vowel, so that hiatus inside the stem
/// (βοηθέω, ποιέω) is left alone.
pub fn contract_from(w: &mut Word, start: usize, mode: ContractMode) {
    let mut i = start;
    while i + 1 < w.len() {
        if let (Seg::N(a), Seg::N(b)) = (w[i], w[i + 1]) {
            let allowed = mode == ContractMode::All || matches!(b.v, V::E | V::EI);
            if let Some(mut r) = contract_pair(a, b).filter(|_| allowed) {
                r.br = a.br;
                r.acc = if a.acc != Acc::None { Acc::Circ } else { b.acc };
                w[i] = Seg::N(r);
                w.remove(i + 1);
                continue;
            }
        }
        i += 1;
    }
}

/// Lengthen a contract stem's final vowel before a tense suffix:
/// α → η (ᾱ after ε, ι, ρ), ε → η, ο → ω.
pub fn lengthen_final_vowel(w: &mut Word) {
    let Some(&i) = nuclei(w).last() else { return };
    let after_eir = i > 0
        && match w[i - 1] {
            Seg::C('ρ') => true,
            Seg::N(n) => matches!(n.v, V::E | V::I),
            _ => false,
        };
    if let Seg::N(n) = &mut w[i] {
        match n.v {
            V::A if after_eir => n.long = true,
            V::A | V::E => {
                n.v = V::H;
                n.long = true;
            }
            V::O => {
                n.v = V::W;
                n.long = true;
            }
            _ => {}
        }
    }
}

fn is_labial(c: char) -> bool {
    matches!(c, 'π' | 'β' | 'φ')
}
fn is_velar(c: char) -> bool {
    matches!(c, 'κ' | 'γ' | 'χ')
}
fn is_dental(c: char) -> bool {
    matches!(c, 'τ' | 'δ' | 'θ')
}

/// Lengthen the vowel before a lost ντ/ν (compensatory lengthening):
/// ο → ου, ε → ει (spurious), α ι υ → long.
fn compensatory_lengthening(w: &mut Word) {
    if let Some(Seg::N(n)) = w.last_mut() {
        match n.v {
            V::O => {
                n.v = V::OU;
                n.spurious = true;
            }
            V::E => {
                n.v = V::EI;
                n.spurious = true;
            }
            _ => {}
        }
        n.long = true;
    }
}

/// Join a stem to an ending that begins with σ (dative plural -σι):
/// φύλακ-σι → φύλαξι, γίγαντ-σι → γίγᾱσι, δαίμον-σι → δαίμοσι.
pub fn join_sigma(stem: &Word, ending: &Word) -> Word {
    let mut w = stem.clone();
    let mut rest = ending.clone();
    if !matches!(rest.first(), Some(Seg::C('σ'))) {
        w.extend(rest);
        return w;
    }
    let last = |w: &Word| match w.last() {
        Some(Seg::C(c)) => Some(*c),
        _ => None,
    };
    if last(&w) == Some('τ') && w.len() >= 2 && w[w.len() - 2] == Seg::C('ν') {
        w.truncate(w.len() - 2);
        compensatory_lengthening(&mut w);
    } else if let Some(c) = last(&w) {
        if is_dental(c) {
            w.pop();
            // νυκτ-σι: after dropping τ, a velar may remain
            if let Some(c2) = last(&w) {
                if is_velar(c2) {
                    w.pop();
                    w.push(Seg::C('ξ'));
                    rest.remove(0);
                }
            }
        } else if c == 'ν' {
            w.pop();
        } else if is_velar(c) {
            w.pop();
            w.push(Seg::C('ξ'));
            rest.remove(0);
        } else if is_labial(c) {
            w.pop();
            w.push(Seg::C('ψ'));
            rest.remove(0);
        } else if c == 'σ' {
            rest.remove(0);
        }
    }
    w.extend(rest);
    w
}

/// Join a perfect middle stem to its ending (Smyth §409):
/// γεγραφ-μαι → γέγραμμαι, -σαι → γέγραψαι, -ται → γέγραπται,
/// -σθε → γέγραφθε; πεπραγ-μαι → πέπραγμαι; πεπειθ-μαι → πέπεισμαι.
pub fn join_perfect_middle(stem: &Word, ending: &Word) -> Word {
    let mut w = stem.clone();
    let mut rest = ending.clone();
    let Some(Seg::C(c)) = w.last().copied() else {
        w.extend(rest);
        return w;
    };
    let first = match rest.first() {
        Some(Seg::C(e)) => *e,
        _ => {
            w.extend(rest);
            return w;
        }
    };
    let second = match rest.get(1) {
        Some(Seg::C(e)) => Some(*e),
        _ => None,
    };
    // σθ after a consonant loses its σ
    if first == 'σ' && second == Some('θ') {
        rest.remove(0);
        let new = if is_labial(c) {
            'φ'
        } else if is_velar(c) {
            'χ'
        } else if is_dental(c) {
            'σ'
        } else {
            c
        };
        w.pop();
        w.push(Seg::C(new));
        if is_dental(c) {
            // πεπειθ-σθε → πέπεισθε (dental becomes σ, θ stays)
        }
        w.extend(rest);
        return w;
    }
    w.pop();
    match first {
        'μ' => {
            let new = if is_labial(c) {
                'μ'
            } else if is_velar(c) {
                'γ'
            } else if is_dental(c) || c == 'ν' {
                'σ'
            } else {
                c
            };
            w.push(Seg::C(new));
        }
        'σ' => {
            rest.remove(0);
            let new = if is_labial(c) {
                'ψ'
            } else if is_velar(c) {
                'ξ'
            } else {
                // dentals and ν drop before σ
                'σ'
            };
            if !(is_dental(c) || c == 'ν' || is_labial(c) || is_velar(c)) {
                w.push(Seg::C(c));
            }
            w.push(Seg::C(new));
        }
        'τ' => {
            let new = if is_labial(c) {
                'π'
            } else if is_velar(c) {
                'κ'
            } else if is_dental(c) {
                'σ'
            } else {
                c
            };
            w.push(Seg::C(new));
        }
        _ => w.push(Seg::C(c)),
    }
    w.extend(rest);
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::greek::{parse, render};

    fn sig(stem: &str) -> String {
        render(&join_sigma(&parse(stem), &parse("σι")))
    }

    fn perf(stem: &str, end: &str) -> String {
        render(&join_perfect_middle(&parse(stem), &parse(end)))
    }

    #[test]
    fn dative_plural() {
        assert_eq!(sig("φυλακ"), "φυλαξι");
        assert_eq!(sig("γιγαντ"), "γιγασι");
        assert_eq!(sig("οδοντ"), "οδουσι");
        assert_eq!(sig("δαιμον"), "δαιμοσι");
        assert_eq!(sig("νυκτ"), "νυξι");
        assert_eq!(sig("ρητορ"), "ρητορσι");
        assert_eq!(sig("κλωπ"), "κλωψι");
        assert_eq!(sig("σωματ"), "σωμασι");
    }

    #[test]
    fn perfect_middle() {
        assert_eq!(perf("γεγραφ", "μαι"), "γεγραμμαι");
        assert_eq!(perf("γεγραφ", "σαι"), "γεγραψαι");
        assert_eq!(perf("γεγραφ", "ται"), "γεγραπται");
        assert_eq!(perf("γεγραφ", "σθε"), "γεγραφθε");
        assert_eq!(perf("πεπραγ", "μαι"), "πεπραγμαι");
        assert_eq!(perf("πεπραγ", "σαι"), "πεπραξαι");
        assert_eq!(perf("πεπειθ", "μαι"), "πεπεισμαι");
        assert_eq!(perf("πεπειθ", "ται"), "πεπεισται");
        assert_eq!(perf("πεπειθ", "σθε"), "πεπεισθε");
        assert_eq!(perf("ηγγελ", "σθε"), "ηγγελθε");
        assert_eq!(perf("λελυ", "μαι"), "λελυμαι");
    }
}
