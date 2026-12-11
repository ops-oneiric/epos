//! L3: dependency parsing (PLAN §9.1). A first-order graph-based parser:
//! every possible head → dependent arc is scored by an averaged perceptron
//! and the best tree is found with Chu–Liu/Edmonds, so non-projective
//! trees (hyperbaton) are as easy as projective ones. Arc features are the
//! rule-like cues a reader uses: part of speech and case of both words,
//! agreement in case/number/gender, the head's lemma with the dependent's
//! case (verb frames, prepositions), direction, distance and what lies
//! between. A second perceptron labels each arc (SBJ, OBJ, ATR, …).

use crate::perceptron::{feat, with_class, Model, Scorer, Trainer};
use epos_morph::tag::*;
use epos_morph::Tag;
use std::io::{self, Read, Write};

/// What the parser sees of a token.
#[derive(Clone, Debug)]
pub struct Node {
    pub form: String,
    pub lemma: String,
    pub tag: Tag,
}

impl Node {
    pub fn root() -> Node {
        Node {
            form: "<root>".into(),
            lemma: "<root>".into(),
            tag: Tag(*b"#########"),
        }
    }
}

/// Feature templates switched off with `EPOS_ABLATE=3,7` (experiments).
fn ablated() -> &'static [u8] {
    static A: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    A.get_or_init(|| {
        std::env::var("EPOS_ABLATE")
            .unwrap_or_default()
            .split(',')
            .filter_map(|x| x.trim().parse().ok())
            .collect()
    })
}

/// `feat`, unless the template is ablated.
fn push(out: &mut Vec<u64>, template: u8, parts: &[&[u8]]) {
    if !ablated().contains(&template) {
        out.push(feat(template, parts));
    }
}

fn ext(t: &Tag) -> [u8; 3] {
    [t.get(POS), t.get(MOOD), t.get(CASE)]
}

fn nominal(t: &Tag) -> bool {
    matches!(t.get(POS), b'n' | b'a' | b'p' | b'l') || t.get(MOOD) == b'p'
}

fn finite(t: &Tag) -> bool {
    t.get(POS) == b'v' && matches!(t.get(MOOD), b'i' | b's' | b'o' | b'm')
}

fn dist_bucket(n: usize) -> u8 {
    match n {
        1 => 1,
        2 => 2,
        3 => 3,
        4..=5 => 4,
        6..=10 => 5,
        _ => 6,
    }
}

fn bucket3(n: usize) -> u8 {
    n.min(2) as u8
}

/// Counts of finite verbs and punctuation before each position, for
/// "what lies between" features.
pub struct Prefix {
    verbs: Vec<usize>,
    puncts: Vec<usize>,
    conjs: Vec<usize>,
}

impl Prefix {
    pub fn new(s: &[Node]) -> Prefix {
        let mut p = Prefix {
            verbs: vec![0],
            puncts: vec![0],
            conjs: vec![0],
        };
        for n in s {
            p.verbs
                .push(p.verbs.last().unwrap() + usize::from(finite(&n.tag)));
            p.puncts
                .push(p.puncts.last().unwrap() + usize::from(n.tag.get(POS) == b'u'));
            p.conjs
                .push(p.conjs.last().unwrap() + usize::from(n.tag.get(POS) == b'c'));
        }
        p
    }

    /// Counts strictly between positions a and b.
    fn between(v: &[usize], a: usize, b: usize) -> usize {
        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        if hi <= lo + 1 {
            0
        } else {
            v[hi] - v[lo + 1]
        }
    }
}

const NONE: [u8; 3] = *b"___";

pub fn arc_features(out: &mut Vec<u64>, s: &[Node], pre: &Prefix, h: usize, d: usize) {
    out.clear();
    let (hn, dn) = (&s[h], &s[d]);
    let (hp, dp) = (ext(&hn.tag), ext(&dn.tag));
    let dir = [u8::from(h < d), dist_bucket(h.abs_diff(d))];
    let hl = hn.lemma.as_bytes();
    let dl = dn.lemma.as_bytes();
    let at = |i: isize| -> [u8; 3] {
        if i < 0 || i as usize >= s.len() {
            NONE
        } else {
            ext(&s[i as usize].tag)
        }
    };
    let (hi, di) = (h as isize, d as isize);
    push(out, 1, &[&hp, &dp]);
    push(out, 2, &[&hp, &dp, &dir]);
    push(out, 3, &[&hn.tag.0, &dp, &dir[..1]]);
    push(out, 4, &[&hp, &dn.tag.0, &dir[..1]]);
    push(out, 5, &[hl, &dp, &dir[..1]]);
    push(out, 6, &[&hp, dl, &dir[..1]]);
    push(out, 7, &[hl, dl]);
    push(out, 8, &[hl, &[dn.tag.get(CASE), dn.tag.get(MOOD)], &dir]);
    push(out, 9, &[dl, &hp, &dir]);
    push(out, 10, &[&hp, &at(hi + 1), &at(di - 1), &dp, &dir[..1]]);
    push(out, 11, &[&at(hi - 1), &hp, &at(di - 1), &dp, &dir[..1]]);
    push(out, 12, &[&hp, &at(hi + 1), &dp, &at(di + 1), &dir[..1]]);
    push(out, 13, &[&at(hi - 1), &hp, &dp, &at(di + 1), &dir[..1]]);
    if h > 0 {
        let between = [
            bucket3(Prefix::between(&pre.verbs, h - 1, d - 1)),
            bucket3(Prefix::between(&pre.puncts, h - 1, d - 1)),
            bucket3(Prefix::between(&pre.conjs, h - 1, d - 1)),
        ];
        push(out, 14, &[&hp, &dp, &between]);
        push(out, 15, &[&hp[..1], &dp[..1], &between, &dir]);
    } else {
        // Attachment to the root: the dependent and where it is.
        let pos = [u8::from(d == 1), u8::from(d == s.len() - 1)];
        push(out, 16, &[&dp, &pos]);
        push(out, 17, &[dl, &dp[..1]]);
        let verbs = bucket3(pre.verbs[s.len() - 1]);
        push(out, 18, &[&dp, &[verbs]]);
    }
    if nominal(&hn.tag) && nominal(&dn.tag) {
        let agree = [
            u8::from(hn.tag.get(CASE) == dn.tag.get(CASE)),
            u8::from(hn.tag.get(NUMBER) == dn.tag.get(NUMBER)),
            u8::from(hn.tag.get(GENDER) == dn.tag.get(GENDER)),
        ];
        push(out, 19, &[&hp[..1], &dp[..1], &agree]);
        push(out, 20, &[&hp, &dp, &agree, &dir]);
    }
    if finite(&hn.tag) && nominal(&dn.tag) && dn.tag.get(CASE) == b'n' {
        // Subject agreement in number.
        let agree = [u8::from(hn.tag.get(NUMBER) == dn.tag.get(NUMBER))];
        push(out, 21, &[&agree, &[hn.tag.get(PERSON)], &dp[..1]]);
    }
    if hn.tag.get(POS) == b'u' {
        push(out, 22, &[hn.form.as_bytes(), &dp, &dir[..1]]);
    }
    if dn.tag.get(POS) == b'u' {
        push(out, 23, &[dn.form.as_bytes(), &hp, &dir]);
    }
    if matches!(hn.tag.get(POS), b'c' | b'u') && h > 0 {
        // Coordination: a conjunct is matched by a word on the other side
        // of the conjunction.
        let opp = if d < h { at(hi + 1) } else { at(hi - 1) };
        push(out, 25, &[&dp, &opp, hl, &dir]);
        push(out, 26, &[&dp[..1], &opp[..1], &dir]);
    }
    if dn.tag.get(POS) == b'c' {
        push(out, 27, &[&hp, &at(di - 1), &at(di + 1), dl]);
    }
    if matches!(hn.tag.get(POS), b'r' | b'c' | b'u' | b'g' | b'd') {
        push(out, 28, &[hl, &dp, &dir]);
    }
    if dn.tag.get(MOOD) == b'p' || dn.tag.get(MOOD) == b'n' {
        push(out, 24, &[&[dn.tag.get(MOOD), dn.tag.get(CASE)], &hp, &dir]);
    }
    if h > 0 && h != d {
        // Each kind of word lying between head and dependent (McDonald et
        // al. 2005): a finite verb or a conjunction in between is strong
        // evidence against the arc, a matching article for it.
        let (lo, hi) = if h < d { (h, d) } else { (d, h) };
        let mut seen: Vec<[u8; 2]> = Vec::new();
        for n in &s[lo + 1..hi] {
            let k = [
                n.tag.get(POS),
                if finite(&n.tag) {
                    b'f'
                } else {
                    n.tag.get(CASE)
                },
            ];
            if !seen.contains(&k) {
                seen.push(k);
            }
        }
        for k in &seen {
            push(out, 29, &[&hp, k, &dp, &dir[..1]]);
            push(out, 30, &[&hp[..1], k, &dp[..1], &dir]);
        }
    }
}

/// Second-order (grandparent) features for g → h → d. They let the parser
/// attach a conjunction where its conjuncts belong (the conjunction's head
/// takes what the conjuncts are), and a preposition where its object fits.
pub fn gp_features(out: &mut Vec<u64>, s: &[Node], g: usize, h: usize, d: usize) {
    out.clear();
    let (gn, hn, dn) = (&s[g], &s[h], &s[d]);
    let (gp, hp, dp) = (ext(&gn.tag), ext(&hn.tag), ext(&dn.tag));
    let dirs = [u8::from(g < h), u8::from(h < d)];
    push(out, 40, &[&gp, &hp, &dp]);
    push(out, 41, &[&gp, &hp, &dp, &dirs]);
    push(out, 42, &[&gp[..1], &hp[..1], &dp[..1], &dirs]);
    push(out, 43, &[&gp, &dp, &dirs]);
    push(out, 44, &[gn.lemma.as_bytes(), &hp, &dp]);
    push(out, 45, &[&gp, hn.lemma.as_bytes(), &dp]);
    push(out, 46, &[&gp, &hp, dn.lemma.as_bytes()]);
    if matches!(hn.tag.get(POS), b'c' | b'u') {
        push(
            out,
            47,
            &[
                gn.lemma.as_bytes(),
                &[dn.tag.get(CASE), dn.tag.get(MOOD)],
                &dp[..1],
            ],
        );
        push(out, 48, &[&gn.tag.0, &dn.tag.0]);
    }
    if nominal(&gn.tag) && nominal(&dn.tag) {
        let agree = [
            u8::from(gn.tag.get(CASE) == dn.tag.get(CASE)),
            u8::from(gn.tag.get(NUMBER) == dn.tag.get(NUMBER)),
        ];
        push(out, 49, &[&agree, &hp, &gp[..1], &dp[..1]]);
    }
}

/// Second-order sibling features: `d` is a child of `h` and `b` is the
/// next child of `h` on the same side, closer to `h` (`b == h` when `d` is
/// the nearest). Sibling scores teach the parser coordination and
/// apposition (conjuncts share a head and a case) and stop it from giving a
/// verb two subjects or two objects.
pub fn sib_features(out: &mut Vec<u64>, s: &[Node], h: usize, b: usize, d: usize) {
    out.clear();
    let (hn, dn) = (&s[h], &s[d]);
    let first = b == h;
    let bp = if first { *b"STA" } else { ext(&s[b].tag) };
    let (hp, dp) = (ext(&hn.tag), ext(&dn.tag));
    let dir = [u8::from(h < d)];
    push(out, 60, &[&hp, &bp, &dp, &dir]);
    push(out, 61, &[&bp, &dp, &dir]);
    push(out, 62, &[&hp[..1], &bp[..1], &dp[..1], &dir]);
    if !first {
        let bn = &s[b];
        push(out, 63, &[bn.lemma.as_bytes(), &dp]);
        push(out, 64, &[&bp, dn.lemma.as_bytes()]);
        push(out, 65, &[hn.lemma.as_bytes(), &bp, &dp]);
        let same = [
            u8::from(bn.tag.get(CASE) == dn.tag.get(CASE)),
            u8::from(bn.tag.get(MOOD) == dn.tag.get(MOOD)),
        ];
        push(out, 66, &[&same, &hp, &bp[..1], &dp[..1]]);
        let gap = (d as isize - b as isize).unsigned_abs().min(5) as u8;
        push(out, 67, &[&bp, &dp, &[gap]]);
    }
}

/// Every (head, inner sibling, dependent) triple of a tree.
pub fn sib_triples(heads: &[usize]) -> Vec<(usize, usize, usize)> {
    let n = heads.len();
    let mut kids: Vec<Vec<usize>> = vec![Vec::new(); n];
    for d in 1..n {
        kids[heads[d]].push(d);
    }
    let mut out = Vec::new();
    for (h, ks) in kids.iter().enumerate() {
        // Left side: nearest first is the largest index below h.
        let mut prev = h;
        for &d in ks.iter().rev().filter(|&&d| d < h) {
            out.push((h, prev, d));
            prev = d;
        }
        let mut prev = h;
        for &d in ks.iter().filter(|&&d| d > h) {
            out.push((h, prev, d));
            prev = d;
        }
    }
    out
}

/// Where `d` would sit among `h`'s children (ignoring `d` itself): its
/// inner neighbour (or `h`) and outer neighbour, on the same side.
fn neighbours(kids: &[usize], h: usize, d: usize) -> (usize, Option<usize>) {
    let left = d < h;
    let dist = |c: usize| (c as isize - h as isize).unsigned_abs();
    let mut inner = (h, 0usize);
    let mut outer: Option<usize> = None;
    for &c in kids {
        if c == d || (c < h) != left {
            continue;
        }
        if dist(c) < dist(d) {
            if dist(c) > inner.1 {
                inner = (c, dist(c));
            }
        } else if outer.is_none_or(|o| dist(c) < dist(o)) {
            outer = Some(c);
        }
    }
    (inner.0, outer)
}

/// Chu–Liu/Edmonds maximum spanning arborescence. `score[h][d]`, node 0 is
/// the root. Returns the head of every node (head[0] = 0).
pub fn mst(score: &[Vec<f32>]) -> Vec<usize> {
    let mut heads = cle(score);
    if let Some(h) = heads.first_mut() {
        *h = 0;
    }
    heads
}

/// CLE on a dense score matrix over nodes 0..n (0 = root).
fn cle(score: &[Vec<f32>]) -> Vec<usize> {
    let n = score.len();
    let mut head = vec![0usize; n];
    for d in 1..n {
        let mut best = (0, f32::NEG_INFINITY);
        for (h, row) in score.iter().enumerate() {
            if h != d && row[d] > best.1 {
                best = (h, row[d]);
            }
        }
        head[d] = best.0;
    }
    // Find a cycle.
    let mut color = vec![0u8; n];
    let mut cycle: Vec<usize> = Vec::new();
    for start in 1..n {
        if color[start] != 0 {
            continue;
        }
        let mut path = Vec::new();
        let mut v = start;
        while v != 0 && color[v] == 0 {
            color[v] = 1;
            path.push(v);
            v = head[v];
        }
        if v != 0 && color[v] == 1 {
            let pos = path.iter().position(|&x| x == v).unwrap();
            cycle = path[pos..].to_vec();
        }
        for p in path {
            color[p] = 2;
        }
        if !cycle.is_empty() {
            break;
        }
    }
    if cycle.is_empty() {
        return head;
    }
    // Contract the cycle into one node c.
    let in_cycle: Vec<bool> = (0..n).map(|v| cycle.contains(&v)).collect();
    let rest: Vec<usize> = (0..n).filter(|&v| !in_cycle[v]).collect();
    let m = rest.len() + 1;
    let c = m - 1;
    let mut sub = vec![vec![f32::NEG_INFINITY; m]; m];
    let mut enter_via = vec![0usize; m]; // for arcs u -> c: which cycle node
    let mut leave_from = vec![0usize; m]; // for arcs c -> w: which cycle node
    for (i, &u) in rest.iter().enumerate() {
        for (j, &w) in rest.iter().enumerate() {
            if i != j {
                sub[i][j] = score[u][w];
            }
        }
        // u -> cycle
        let mut best = (0, f32::NEG_INFINITY);
        for &v in &cycle {
            let s = score[u][v] - score[head[v]][v];
            if s > best.1 {
                best = (v, s);
            }
        }
        sub[i][c] = best.1;
        enter_via[i] = best.0;
        // cycle -> u (not to the root)
        if u != 0 {
            let mut best = (0, f32::NEG_INFINITY);
            for &v in &cycle {
                if score[v][u] > best.1 {
                    best = (v, score[v][u]);
                }
            }
            sub[c][i] = best.1;
            leave_from[i] = best.0;
        }
    }
    let sh = cle(&sub);
    let mut out = head.clone();
    for (i, &u) in rest.iter().enumerate().skip(1) {
        out[u] = if sh[i] == c {
            leave_from[i]
        } else {
            rest[sh[i]]
        };
    }
    // The arc entering the cycle breaks it at its target.
    let entering = sh[c];
    let v = enter_via[entering];
    out[v] = rest[entering];
    out
}

pub struct Parser<S> {
    pub arcs: S,
    pub labels: S,
    pub label_names: Vec<String>,
}

pub fn label_features(out: &mut Vec<u64>, s: &[Node], heads: &[usize], d: usize) {
    out.clear();
    let h = heads[d];
    let (hn, dn) = (&s[h], &s[d]);
    let g = if h == 0 { 0 } else { heads[h] };
    let gp = if h == 0 { NONE } else { ext(&s[g].tag) };
    let (hp, dp) = (ext(&hn.tag), ext(&dn.tag));
    let dir = [u8::from(h < d)];
    out.push(feat(1, &[&dn.tag.0]));
    out.push(feat(2, &[&dp]));
    out.push(feat(3, &[&hp, &dp, &dir]));
    out.push(feat(4, &[hn.lemma.as_bytes(), &dp]));
    out.push(feat(5, &[dn.lemma.as_bytes(), &dp[..1]]));
    out.push(feat(
        6,
        &[hn.lemma.as_bytes(), &[dn.tag.get(CASE), dn.tag.get(MOOD)]],
    ));
    out.push(feat(7, &[&gp, &hp, &dp]));
    out.push(feat(8, &[&gp, &dp, &dir]));
    out.push(feat(9, &[hn.form.as_bytes(), &dp]));
    out.push(feat(10, &[&hn.tag.0, &dn.tag.0]));
    if matches!(hn.tag.get(POS), b'c' | b'u') {
        // Conjuncts carry the relation of the whole coordination (_CO).
        out.push(feat(11, &[&gp, &dp, s[g].lemma.as_bytes()]));
    }
    // Siblings: is there already a nominative/accusative dependent?
    let mut sib = [0u8; 3];
    for (i, &hh) in heads.iter().enumerate().skip(1) {
        if hh == h && i != d {
            match s[i].tag.get(CASE) {
                b'n' => sib[0] = 1,
                b'a' => sib[1] = 1,
                b'd' => sib[2] = 1,
                _ => {}
            }
        }
    }
    out.push(feat(12, &[&sib, &dp, &hp[..1]]));
    let nchildren = heads.iter().skip(1).filter(|&&x| x == d).count().min(3) as u8;
    out.push(feat(13, &[&[nchildren], &dp]));
    // Voice and mood of the head decide SBJ/OBJ for a case (passive verbs
    // and infinitives with accusative subjects).
    let hv = [hn.tag.get(VOICE), hn.tag.get(MOOD), dn.tag.get(CASE)];
    out.push(feat(14, &[&hv, &dir, &dp[..1]]));
    out.push(feat(
        15,
        &[hn.lemma.as_bytes(), &hv[..1], &[dn.tag.get(CASE)], &dir],
    ));
    // What the dependent itself governs: article, preposition, infinitive.
    let mut own = [0u8; 4];
    for (i, &hh) in heads.iter().enumerate().skip(1) {
        if hh == d {
            match s[i].tag.get(POS) {
                b'l' => own[0] = 1,
                b'r' => own[1] = 1,
                b'v' if s[i].tag.get(MOOD) == b'n' => own[2] = 1,
                b'v' => own[3] = 1,
                _ => {}
            }
        }
    }
    out.push(feat(16, &[&own, &dp, &hp[..1]]));
    out.push(feat(17, &[dn.form.as_bytes(), &hp[..1]]));
    let dist = (d as isize - h as isize).unsigned_abs().min(6) as u8;
    out.push(feat(18, &[&[dist], &dir, &dp, &hp[..1]]));
    {
        // The governing word of a coordination or preposition, which decides
        // the function the whole group carries (OBJ_CO, ADV under AuxP).
        let gl = s[g].lemma.as_bytes();
        out.push(feat(20, &[gl, &hp[..1], &dp]));
        out.push(feat(
            21,
            &[&s[g].tag.0, &hp[..1], &[dn.tag.get(CASE), dn.tag.get(MOOD)]],
        ));
        // The dependent's own children: does it head an article, a subject?
        let kids: Vec<usize> = (1..heads.len()).filter(|&i| heads[i] == d).collect();
        let first = kids.first().map_or(NONE, |&k| ext(&s[k].tag));
        out.push(feat(22, &[&dp, &first, &[kids.len().min(3) as u8]]));
        out.push(feat(23, &[dn.lemma.as_bytes(), hn.lemma.as_bytes()]));
        let pos_in = [u8::from(d == 1), u8::from(d + 1 == s.len())];
        out.push(feat(24, &[&dp, &pos_in, &hp[..1]]));
    }
    if matches!(hn.tag.get(POS), b'c' | b'u') && g != 0 {
        // Conjuncts: the governing word's voice/mood with the conjunct's case.
        let gt = &s[g].tag;
        out.push(feat(
            19,
            &[
                &[gt.get(VOICE), gt.get(MOOD), dn.tag.get(CASE)],
                &dp[..1],
                &[u8::from(g < h)],
            ],
        ));
    }
}

impl<S: Scorer> Parser<S> {
    pub fn scores(&self, s: &[Node]) -> Vec<Vec<f32>> {
        let n = s.len();
        let pre = Prefix::new(s);
        let mut fv = Vec::new();
        let mut m = vec![vec![f32::NEG_INFINITY; n]; n];
        for (h, row) in m.iter_mut().enumerate() {
            for (d, cell) in row.iter_mut().enumerate().skip(1) {
                if h != d {
                    arc_features(&mut fv, s, &pre, h, d);
                    *cell = self.arcs.score(&fv);
                }
            }
        }
        m
    }

    pub fn label(&self, s: &[Node], heads: &[usize], d: usize, fv: &mut Vec<u64>) -> usize {
        label_features(fv, s, heads, d);
        let mut best = (0, f32::NEG_INFINITY);
        let mut cf = Vec::with_capacity(fv.len());
        for k in 0..self.label_names.len() {
            cf.clear();
            cf.extend(fv.iter().map(|f| with_class(*f, k as u32)));
            let sc = self.labels.score(&cf);
            if sc > best.1 {
                best = (k, sc);
            }
        }
        best.0
    }

    /// Best tree under first-order scores, then improved by single head
    /// changes under first- plus second-order scores (McDonald & Pereira
    /// 2006).
    pub fn decode(&self, s: &[Node]) -> Vec<usize> {
        let arcs = self.scores(s);
        let mut heads = mst(&arcs);
        let n = s.len();
        let mut cache: std::collections::HashMap<(usize, usize, usize), f32> = Default::default();
        let mut fv = Vec::new();
        let mut gp = |g: usize, h: usize, d: usize| -> f32 {
            if h == 0 {
                return 0.0;
            }
            *cache.entry((g, h, d)).or_insert_with(|| {
                gp_features(&mut fv, s, g, h, d);
                self.arcs.score(&fv)
            })
        };
        let mut scache: std::collections::HashMap<(usize, usize, usize), f32> = Default::default();
        let mut sv = Vec::new();
        let mut sib = |h: usize, b: usize, d: usize| -> f32 {
            *scache.entry((h, b, d)).or_insert_with(|| {
                sib_features(&mut sv, s, h, b, d);
                self.arcs.score(&sv)
            })
        };
        let mut children: Vec<Vec<usize>> = vec![Vec::new(); n];
        for d in 1..n {
            children[heads[d]].push(d);
        }
        for _ in 0..(2 * n).max(4) {
            let mut best = (0usize, 0usize, 1e-6f32);
            for d in 1..n {
                let h = heads[d];
                let mut old = arcs[h][d]
                    + gp(heads[h], h, d)
                    + children[d].iter().map(|&c| gp(h, d, c)).sum::<f32>();
                // Taking d away from h joins its two neighbours.
                let (a, b) = neighbours(&children[h], h, d);
                old += sib(h, a, d);
                if let Some(b) = b {
                    old += sib(h, d, b) - sib(h, a, b);
                }
                for h2 in 0..n {
                    if h2 == d || h2 == h || arcs[h2][d] == f32::NEG_INFINITY {
                        continue;
                    }
                    // h2 must not be a descendant of d.
                    let mut a = h2;
                    let mut cyc = false;
                    while a != 0 {
                        if a == d {
                            cyc = true;
                            break;
                        }
                        a = heads[a];
                    }
                    if cyc {
                        continue;
                    }
                    let mut new = arcs[h2][d]
                        + gp(heads[h2], h2, d)
                        + children[d].iter().map(|&c| gp(h2, d, c)).sum::<f32>();
                    let (a, b) = neighbours(&children[h2], h2, d);
                    new += sib(h2, a, d);
                    if let Some(b) = b {
                        new += sib(h2, d, b) - sib(h2, a, b);
                    }
                    if new - old > best.2 {
                        best = (d, h2, new - old);
                    }
                }
            }
            if best.0 == 0 {
                break;
            }
            let (d, h2, _) = best;
            let h = heads[d];
            children[h].retain(|&c| c != d);
            children[h2].push(d);
            heads[d] = h2;
        }
        heads
    }

    /// Parse a sentence (node 0 is the root): heads and relation names.
    pub fn parse(&self, s: &[Node]) -> (Vec<usize>, Vec<String>) {
        let heads = self.decode(s);
        let mut fv = Vec::new();
        let mut rels = vec![String::new(); s.len()];
        for (d, rel) in rels.iter_mut().enumerate().skip(1) {
            *rel = self.label_names[self.label(s, &heads, d, &mut fv)].clone();
        }
        (heads, rels)
    }
}

impl Parser<Model> {
    pub fn write(&self, out: &mut impl Write) -> io::Result<()> {
        out.write_all(b"EPOSPAR2")?;
        self.arcs.write(out)?;
        self.labels.write(out)?;
        let names = self.label_names.join("\n");
        out.write_all(&(names.len() as u64).to_le_bytes())?;
        out.write_all(names.as_bytes())
    }

    pub fn read(inp: &mut impl Read) -> io::Result<Self> {
        let mut magic = [0u8; 8];
        inp.read_exact(&mut magic)?;
        if &magic != b"EPOSPAR2" {
            return Err(epos_morph::format_error(
                "parser model",
                b"EPOSPAR2",
                &magic,
            ));
        }
        let arcs = Model::read(inp)?;
        let labels = Model::read(inp)?;
        let mut b8 = [0u8; 8];
        inp.read_exact(&mut b8)?;
        let mut buf = vec![0u8; u64::from_le_bytes(b8) as usize];
        inp.read_exact(&mut buf)?;
        let names = String::from_utf8(buf).map_err(|e| io::Error::other(e.to_string()))?;
        Ok(Parser {
            arcs,
            labels,
            label_names: names.lines().map(String::from).collect(),
        })
    }

    /// Load a model file: the weights stay in the mapped file.
    pub fn load(path: &std::path::Path) -> io::Result<Self> {
        let bytes = crate::perceptron::map_file(path)?;
        let b = AsRef::<[u8]>::as_ref(&*bytes);
        if b.get(..8) != Some(b"EPOSPAR2".as_slice()) {
            return Err(epos_morph::format_error("parser model", b"EPOSPAR2", b));
        }
        let mut at = 8;
        let arcs = Model::in_place(&bytes, &mut at)?;
        let labels = Model::in_place(&bytes, &mut at)?;
        let mut rest = &b[at..];
        let mut b8 = [0u8; 8];
        rest.read_exact(&mut b8)?;
        let n = u64::from_le_bytes(b8) as usize;
        let names =
            std::str::from_utf8(rest.get(..n).ok_or_else(|| io::Error::other("truncated"))?)
                .map_err(|e| io::Error::other(e.to_string()))?;
        Ok(Parser {
            arcs,
            labels,
            label_names: names.lines().map(String::from).collect(),
        })
    }
}

/// A training tree: nodes (0 = root) with gold heads and relations.
pub struct TreeExample {
    pub nodes: Vec<Node>,
    pub heads: Vec<usize>,
    pub rels: Vec<usize>,
}

pub fn train(trees: &[TreeExample], label_names: Vec<String>, epochs: usize) -> Parser<Model> {
    let mut p = Parser {
        arcs: Trainer::default(),
        labels: Trainer::default(),
        label_names,
    };
    let mut fv = Vec::new();
    let mut order: Vec<usize> = (0..trees.len()).collect();
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    for epoch in 0..epochs {
        for i in (1..order.len()).rev() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            order.swap(i, (seed % (i as u64 + 1)) as usize);
        }
        let (mut right, mut lright, mut total) = (0usize, 0usize, 0usize);
        for &t in &order {
            let ex = &trees[t];
            let s = &ex.nodes;
            let pre = Prefix::new(s);
            let pred = p.decode(s);
            p.arcs.tick();
            let gold = &ex.heads;
            // Feature differences between the gold and predicted trees.
            let mut plus: Vec<u64> = Vec::new();
            let mut minus: Vec<u64> = Vec::new();
            for d in 1..s.len() {
                total += 1;
                if pred[d] == gold[d] {
                    right += 1;
                } else {
                    arc_features(&mut fv, s, &pre, gold[d], d);
                    plus.extend_from_slice(&fv);
                    arc_features(&mut fv, s, &pre, pred[d], d);
                    minus.extend_from_slice(&fv);
                }
                let (gh, ph) = (gold[d], pred[d]);
                let (gg, pg) = (gold[gh], pred[ph]);
                if (gg, gh) != (pg, ph) {
                    if gh != 0 {
                        gp_features(&mut fv, s, gg, gh, d);
                        plus.extend_from_slice(&fv);
                    }
                    if ph != 0 {
                        gp_features(&mut fv, s, pg, ph, d);
                        minus.extend_from_slice(&fv);
                    }
                }
            }
            let (gs, ps) = (sib_triples(gold), sib_triples(&pred));
            for t in gs.iter().filter(|t| !ps.contains(t)) {
                sib_features(&mut fv, s, t.0, t.1, t.2);
                plus.extend_from_slice(&fv);
            }
            for t in ps.iter().filter(|t| !gs.contains(t)) {
                sib_features(&mut fv, s, t.0, t.1, t.2);
                minus.extend_from_slice(&fv);
            }
            p.arcs.update(&plus, 1.0);
            p.arcs.update(&minus, -1.0);
            // Labels are learned on the gold tree.
            for d in 1..s.len() {
                let guess = p.label(s, &ex.heads, d, &mut fv);
                p.labels.tick();
                if guess == ex.rels[d] {
                    lright += 1;
                } else {
                    let base = fv.clone();
                    let up: Vec<u64> = base
                        .iter()
                        .map(|f| with_class(*f, ex.rels[d] as u32))
                        .collect();
                    let down: Vec<u64> =
                        base.iter().map(|f| with_class(*f, guess as u32)).collect();
                    p.labels.update(&up, 1.0);
                    p.labels.update(&down, -1.0);
                }
            }
        }
        eprintln!(
            "parser epoch {}: heads {:.2}%, labels (gold tree) {:.2}%",
            epoch + 1,
            100.0 * right as f64 / total.max(1) as f64,
            100.0 * lright as f64 / total.max(1) as f64
        );
    }
    Parser {
        // Averaged weights below 0.5 are noise: dropping them removes 15% of
        // the records at no measured cost (validation LAS 66.22 vs 66.26
        // unpruned; a floor of 1.0 costs 0.3, 2.0 costs 1.2).
        arcs: p.arcs.average(0.5),
        labels: p.labels.average(0.5),
        label_names: p.label_names,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mst_breaks_cycles() {
        let ni = f32::NEG_INFINITY;
        // 1 and 2 prefer each other; the root prefers 1.
        let s = vec![
            vec![ni, 5.0, 1.0, 1.0],
            vec![ni, ni, 10.0, 2.0],
            vec![ni, 9.0, ni, 1.0],
            vec![ni, 1.0, 1.0, ni],
        ];
        let h = mst(&s);
        assert_eq!(h[1], 0);
        assert_eq!(h[2], 1);
        assert_eq!(h[3], 1);
    }
}
