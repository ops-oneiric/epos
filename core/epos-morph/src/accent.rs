//! Accent as computation (plan §7.5).
//!
//! Accents are never stored on stems or endings, except endings whose accent
//! is fixed by the grammar (λιπεῖν, λυθείς), which are written into the
//! paradigm data and bypass placement. Placement is recessive for finite
//! verbs and persistent for nominals, with fixed-position exceptions.

use crate::greek::{nuc, nuc_mut, nuclei, Acc, Seg, Word, V};

#[derive(Clone, Copy, Default)]
pub struct Opts {
    /// Final -οι/-αι count long (optative).
    pub final_diphthong_long: bool,
}

pub fn clear(w: &mut [Seg]) {
    for s in w.iter_mut() {
        if let Seg::N(n) = s {
            n.acc = Acc::None;
        }
    }
}

pub fn has_accent(w: &[Seg]) -> bool {
    w.iter()
        .any(|s| matches!(s, Seg::N(n) if n.acc != Acc::None))
}

/// Final -αι and -οι count as short for accent, except in the optative.
pub fn ultima_long(w: &Word, o: Opts) -> bool {
    let nu = nuclei(w);
    let Some(&i) = nu.last() else { return false };
    let n = nuc(w, i);
    if !o.final_diphthong_long && matches!(n.v, V::AI | V::OI) && i + 1 == w.len() {
        return false;
    }
    n.long
}

fn penult_type(w: &Word, i: usize, o: Opts) -> Acc {
    // σωτῆρα rule: long accented penult + short ultima takes the circumflex.
    if nuc(w, i).long && !ultima_long(w, o) {
        Acc::Circ
    } else {
        Acc::Acute
    }
}

fn set(w: &mut Word, i: usize, a: Acc) {
    nuc_mut(w, i).acc = a;
}

/// Recessive accent: as far from the end as the law of limitation allows.
pub fn recessive(w: &mut Word, o: Opts) {
    clear(w);
    let nu = nuclei(w);
    let n = nu.len();
    match n {
        0 => {}
        1 => {
            let a = if nuc(w, nu[0]).long {
                Acc::Circ
            } else {
                Acc::Acute
            };
            set(w, nu[0], a);
        }
        _ if ultima_long(w, o) => set(w, nu[n - 2], Acc::Acute),
        2 => {
            let a = penult_type(w, nu[0], o);
            set(w, nu[0], a);
        }
        _ => set(w, nu[n - 3], Acc::Acute),
    }
}

/// Fixed accent on the penult (λῦσαι, λελύσθαι).
pub fn on_penult(w: &mut Word, o: Opts) {
    clear(w);
    let nu = nuclei(w);
    if nu.len() < 2 {
        return recessive(w, o);
    }
    let i = nu[nu.len() - 2];
    let a = penult_type(w, i, o);
    set(w, i, a);
}

/// Accent on the ultima: circumflex if `circ_if_long` and the vowel is long.
pub fn on_ultima(w: &mut Word, circ_if_long: bool) {
    clear(w);
    if let Some(&i) = nuclei(w).last() {
        let a = if circ_if_long && nuc(w, i).long {
            Acc::Circ
        } else {
            Acc::Acute
        };
        set(w, i, a);
    }
}

/// Persistent accent: stays on the lexical syllable (counted from the start
/// of the word) unless the law of limitation pushes it right. `circ_ultima`
/// gives a long accented ultima the circumflex (oxytone gen./dat. σοφοῦ,
/// contracted endings ἀληθοῦς).
pub fn persistent(w: &mut Word, lex_syllable: usize, lex_acc: Acc, circ_ultima: bool, o: Opts) {
    clear(w);
    let nu = nuclei(w);
    let n = nu.len();
    if n == 0 {
        return;
    }
    let ul = ultima_long(w, o);
    let earliest = if ul {
        n.saturating_sub(2)
    } else {
        n.saturating_sub(3)
    };
    let syl = lex_syllable.max(earliest).min(n - 1);
    let i = nu[syl];
    let a = if syl == n - 1 {
        let long = nuc(w, i).long;
        if long && (circ_ultima || lex_acc == Acc::Circ) {
            Acc::Circ
        } else {
            Acc::Acute
        }
    } else if syl == n - 2 {
        penult_type(w, i, o)
    } else {
        Acc::Acute
    };
    set(w, i, a);
}

/// Position (syllable index from the start) and kind of a word's accent.
pub fn lexical_accent(w: &Word) -> Option<(usize, Acc)> {
    nuclei(w).iter().enumerate().find_map(|(syl, &i)| {
        let a = nuc(w, i).acc;
        (a != Acc::None).then_some((syl, a))
    })
}
