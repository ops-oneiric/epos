//! Accent as computation (plan §7.5).
//!
//! Accents are never stored on stems or endings. They are placed by rule:
//! recessive for finite verbs, persistent for nouns, with fixed exceptions
//! (for example the aorist active infinitive is always accented on the penult).

use crate::greek::{nuc, nuc_mut, nuclei, Acc, Seg, Word, V};

pub fn clear(w: &mut Word) {
    for s in w.iter_mut() {
        if let Seg::N(n) = s {
            n.acc = Acc::None;
        }
    }
}

/// Final -αι and -οι count as short for accent (except in the optative and
/// the locative οἴκοι, which the spike does not generate yet).
pub fn ultima_long(w: &Word) -> bool {
    let nu = nuclei(w);
    let Some(&i) = nu.last() else { return false };
    let n = nuc(w, i);
    if matches!(n.v, V::AI | V::OI) && i + 1 == w.len() {
        return false;
    }
    n.long
}

fn penult_type(w: &Word, i: usize) -> Acc {
    // σωτῆρα rule: long accented penult + short ultima takes the circumflex.
    if nuc(w, i).long && !ultima_long(w) {
        Acc::Circ
    } else {
        Acc::Acute
    }
}

/// Recessive accent: as far from the end as the law of limitation allows.
pub fn recessive(w: &mut Word) {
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
            nuc_mut(w, nu[0]).acc = a;
        }
        _ if ultima_long(w) => nuc_mut(w, nu[n - 2]).acc = Acc::Acute,
        2 => {
            let a = penult_type(w, nu[0]);
            nuc_mut(w, nu[0]).acc = a;
        }
        _ => nuc_mut(w, nu[n - 3]).acc = Acc::Acute,
    }
}

/// Fixed accent on the penult (aorist active infinitive: λῦσαι, τιμῆσαι).
pub fn on_penult(w: &mut Word) {
    clear(w);
    let nu = nuclei(w);
    if nu.len() < 2 {
        return recessive(w);
    }
    let i = nu[nu.len() - 2];
    let a = penult_type(w, i);
    nuc_mut(w, i).acc = a;
}

/// Persistent accent: stays on the lemma's accented syllable (counted from
/// the start of the word) unless the law of limitation pushes it right.
/// `oxytone_circ` gives the circumflex that oxytone 1st/2nd declension
/// nouns take on a long ultima in the genitive and dative (ποταμοῦ, ποταμῷ).
pub fn persistent(w: &mut Word, lex_syllable: usize, lex_acc: Acc, oxytone_circ: bool) {
    clear(w);
    let nu = nuclei(w);
    let n = nu.len();
    if n == 0 {
        return;
    }
    let ul = ultima_long(w);
    let earliest = if ul {
        n.saturating_sub(2)
    } else {
        n.saturating_sub(3)
    };
    let syl = lex_syllable.max(earliest).min(n - 1);
    let i = nu[syl];
    let a = if syl == n - 1 {
        let long = nuc(w, i).long;
        if long && (oxytone_circ || lex_acc == Acc::Circ) {
            Acc::Circ
        } else {
            Acc::Acute
        }
    } else if syl == n - 2 {
        penult_type(w, i)
    } else {
        Acc::Acute
    };
    nuc_mut(w, i).acc = a;
}

/// Position (syllable index from the start) and kind of a word's accent.
pub fn lexical_accent(w: &Word) -> Option<(usize, Acc)> {
    nuclei(w).iter().enumerate().find_map(|(syl, &i)| {
        let a = nuc(w, i).acc;
        (a != Acc::None).then_some((syl, a))
    })
}
