//! Sound rules that apply after accentuation: vowel contraction (Attic) and
//! the lengthening of a contract stem's final vowel before a suffix.

use crate::greek::{nuclei, Acc, Nuc, Seg, Word, V};

fn mk(v: V, isub: bool, spurious: bool) -> Nuc {
    let mut n = Nuc::new(v);
    n.long = true;
    n.isub = isub;
    n.spurious = spurious;
    n
}

/// Attic contraction of two adjacent vowels (Smyth §§48–59), as far as the
/// α-, ε- and ο-contract verbs need it.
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

/// Contract every pair of adjacent vowels, left to right, carrying the
/// accent across: if the first vowel was accented the result takes the
/// circumflex; otherwise it keeps the second vowel's accent.
pub fn contract(w: &mut Word) {
    let mut i = 0;
    while i + 1 < w.len() {
        if let (Seg::N(a), Seg::N(b)) = (w[i], w[i + 1]) {
            if let Some(mut r) = contract_pair(a, b) {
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
                *n = Nuc {
                    v: V::H,
                    long: true,
                    ..*n
                }
            }
            V::O => {
                *n = Nuc {
                    v: V::W,
                    long: true,
                    ..*n
                }
            }
            _ => {}
        }
    }
}
