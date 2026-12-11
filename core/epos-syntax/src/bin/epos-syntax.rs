//! Train and evaluate the tagger and parser, or parse text.
//!
//!   epos-syntax train DEV.conll[,MORE.conll]   (writes grammar/models/*.bin)
//!   epos-syntax eval TEST.conll
//!   epos-syntax prep TRAIN.conll[,MORE] OUT.conll   (jackknife-tagged trees, for experiments)
//!   epos-syntax pexp TREES.conll [epochs]           (train the parser alone; score on every 10th tree)
//!   epos-syntax parse "ὁ ἀνὴρ τὸν παῖδα ἔλυσεν."

use epos_syntax::conll::{self, is_punct};
use epos_syntax::lemma::Equivalences;
use epos_syntax::parser::{self, Node, TreeExample};
use epos_syntax::tagger::{self, Cand, Context, Example, Memory};
use epos_syntax::{models_dir, Pipeline};
use std::collections::HashMap;
use std::io::{self, BufWriter};
use std::time::Instant;

fn grammar_dir() -> std::path::PathBuf {
    models_dir().join("..")
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("prep") => prep(&args[1], &args[2]),
        Some("pexp") => pexp(
            &args[1],
            args.get(2).and_then(|a| a.parse().ok()).unwrap_or(8),
        ),
        Some("train") => train(
            &args[1],
            args.get(2).map_or(8, |s| s.parse().unwrap()),
            args.get(3).map_or(8, |s| s.parse().unwrap()),
        ),
        Some("eval") => eval(&args[1], args.get(2).is_some_and(|a| a == "--gold-tags")),
        Some("parse") => parse(&args[1..].join(" ")),
        _ => {
            eprintln!("usage: epos-syntax train DEV.conll [tagger-epochs parser-epochs] | eval TEST.conll | parse TEXT");
            Ok(())
        }
    }
}

fn train(path: &str, tagger_epochs: usize, parser_epochs: usize) -> io::Result<()> {
    let t0 = Instant::now();
    // Several training files may be given, separated by commas.
    let mut sents = Vec::new();
    for p in path.split(',') {
        sents.extend(conll::read(&std::fs::read_to_string(p)?));
    }
    let an = epos_morph::load_analyzer()?;
    let eq = Equivalences::load(&grammar_dir());
    eprintln!(
        "{} sentences; analyzer ready in {:.1}s",
        sents.len(),
        t0.elapsed().as_secs_f32()
    );

    let all: Vec<&conll::Sentence> = sents.iter().collect();
    let memory = memory_of(&all);
    let mut cache: HashMap<String, Vec<Cand>> = HashMap::new();
    let examples = build_examples(&an, &eq, &mut cache, &all, &memory, true);
    eprintln!("candidates ready in {:.1}s", t0.elapsed().as_secs_f32());
    let tg = tagger::train(&examples, memory, tagger_epochs);

    let (trees, names) = jackknife(&an, &eq, &mut cache, &sents, tagger_epochs, &t0);
    let p = parser::train(&trees, names, parser_epochs);

    let dir = models_dir();
    std::fs::create_dir_all(&dir)?;
    tg.write(&mut BufWriter::new(std::fs::File::create(
        dir.join("tagger.bin"),
    )?))?;
    p.write(&mut BufWriter::new(std::fs::File::create(
        dir.join("parser.bin"),
    )?))?;
    eprintln!(
        "wrote {} tagger and {}+{} parser weights in {:.1}s",
        tg.model.len(),
        p.arcs.len(),
        p.labels.len(),
        t0.elapsed().as_secs_f32()
    );
    Ok(())
}

/// Trees whose lemmas and tags come from a tagger that did not see them:
/// each fifth of the treebank is tagged by a tagger trained (with its
/// memory) on the other four fifths, so the parser learns from tags as good
/// as they will be on new text.
fn jackknife(
    an: &epos_morph::Analyzer,
    eq: &Equivalences,
    cache: &mut HashMap<String, Vec<Cand>>,
    sents: &[conll::Sentence],
    tagger_epochs: usize,
    t0: &Instant,
) -> (Vec<TreeExample>, Vec<String>) {
    const FOLDS: usize = 5;
    let mut tagged: Vec<Option<(Example, Vec<usize>)>> = (0..sents.len()).map(|_| None).collect();
    for k in 0..FOLDS {
        let train_part: Vec<&conll::Sentence> = sents
            .iter()
            .enumerate()
            .filter(|(i, _)| i % FOLDS != k)
            .map(|(_, s)| s)
            .collect();
        let held: Vec<usize> = (0..sents.len()).filter(|i| i % FOLDS == k).collect();
        let mem = memory_of(&train_part);
        let ex = build_examples(an, eq, cache, &train_part, &mem, true);
        let fold_tagger = tagger::train(&ex, mem, tagger_epochs);
        let held_sents: Vec<&conll::Sentence> = held.iter().map(|&i| &sents[i]).collect();
        let held_ex = build_examples(an, eq, cache, &held_sents, &fold_tagger.memory, false);
        for (i, e) in held.into_iter().zip(held_ex) {
            let chosen = fold_tagger.tag(&Context::new(&e.forms, &e.cands));
            tagged[i] = Some((e, chosen));
        }
        eprintln!("fold {} tagged ({:.1}s)", k + 1, t0.elapsed().as_secs_f32());
    }

    let mut names: Vec<String> = Vec::new();
    let mut trees = Vec::new();
    for (s, t) in sents.iter().zip(&tagged) {
        let (ex, chosen) = t.as_ref().unwrap();
        let chosen = chosen.clone();
        let mut nodes = vec![Node::root()];
        let mut heads = vec![0];
        let mut rels = vec![0];
        for (i, g) in s.tokens.iter().enumerate() {
            let c = &ex.cands[i][chosen[i]];
            nodes.push(Node {
                form: tagger::lower(&g.form),
                lemma: c.lemma.clone(),
                tag: c.tag,
            });
            heads.push(g.head.min(s.tokens.len()));
            let k = names.iter().position(|n| *n == g.rel).unwrap_or_else(|| {
                names.push(g.rel.clone());
                names.len() - 1
            });
            rels.push(k);
        }
        trees.push(TreeExample { nodes, heads, rels });
    }
    (trees, names)
}

/// Write jackknife-tagged training trees (predicted lemma and tag, gold
/// head and relation) in the treebank format, so parser experiments need
/// not re-run the taggers.
fn prep(path: &str, out: &str) -> io::Result<()> {
    let t0 = Instant::now();
    let mut sents = Vec::new();
    for p in path.split(',') {
        sents.extend(conll::read(&std::fs::read_to_string(p)?));
    }
    let an = epos_morph::load_analyzer()?;
    let eq = Equivalences::load(&grammar_dir());
    let mut cache = HashMap::new();
    let (trees, names) = jackknife(&an, &eq, &mut cache, &sents, 6, &t0);
    let mut text = String::new();
    for (s, t) in sents.iter().zip(&trees) {
        text.push_str(&format!("# {}\n", s.id));
        for i in 1..t.nodes.len() {
            let n = &t.nodes[i];
            text.push_str(&format!(
                "{i}\t{}\t{}\t{}\t{}\t{}\n",
                s.tokens[i - 1].form,
                n.lemma,
                n.tag.as_str(),
                t.heads[i],
                names[t.rels[i]]
            ));
        }
        text.push('\n');
    }
    std::fs::write(out, text)?;
    eprintln!(
        "wrote {} trees in {:.1}s",
        trees.len(),
        t0.elapsed().as_secs_f32()
    );
    Ok(())
}

/// Parser experiment: train on nine tenths of the prepared trees and score
/// heads (UAS) and heads with relations (LAS) on the rest, punctuation
/// excluded. The held-out treebank test split is not involved.
fn pexp(path: &str, epochs: usize) -> io::Result<()> {
    let t0 = Instant::now();
    let sents = conll::read(&std::fs::read_to_string(path)?);
    let mut names: Vec<String> = Vec::new();
    let mut train = Vec::new();
    let mut valid = Vec::new();
    for (k, s) in sents.iter().enumerate() {
        let mut nodes = vec![Node::root()];
        let mut heads = vec![0];
        let mut rels = vec![0];
        for g in &s.tokens {
            nodes.push(Node {
                form: tagger::lower(&g.form),
                lemma: g.lemma.clone(),
                tag: g.tag,
            });
            heads.push(g.head.min(s.tokens.len()));
            let r = names.iter().position(|n| *n == g.rel).unwrap_or_else(|| {
                names.push(g.rel.clone());
                names.len() - 1
            });
            rels.push(r);
        }
        let t = TreeExample { nodes, heads, rels };
        if k % 10 == 0 {
            valid.push(t);
        } else {
            train.push(t);
        }
    }
    let p = parser::train(&train, names, epochs);
    let (mut n, mut u, mut l) = (0usize, 0usize, 0usize);
    for t in &valid {
        let (heads, rels) = p.parse(&t.nodes);
        for d in 1..t.nodes.len() {
            if t.nodes[d].tag.get(0) == b'u' {
                continue;
            }
            n += 1;
            if heads[d] == t.heads[d] {
                u += 1;
                l += usize::from(rels[d] == p.label_names[t.rels[d]]);
            }
        }
    }
    println!(
        "valid {} trees {} words: UAS {:.2}% LAS {:.2}% ({} arc + {} label weights, {:.0}s)",
        valid.len(),
        n,
        100.0 * u as f64 / n as f64,
        100.0 * l as f64 / n as f64,
        p.arcs.len(),
        p.labels.len(),
        t0.elapsed().as_secs_f32()
    );
    Ok(())
}

fn memory_of(sents: &[&conll::Sentence]) -> Memory {
    let mut memory = Memory::default();
    for s in sents {
        for g in &s.tokens {
            if !is_punct(g) {
                memory.add(&g.form, &g.lemma, g.tag);
            }
        }
    }
    memory.finish();
    memory
}

/// Candidates for every token, with the gold-agreeing ones marked.
/// `leave_one_out`: a token's own occurrence does not count in the memory.
fn build_examples(
    an: &epos_morph::Analyzer,
    eq: &Equivalences,
    cache: &mut HashMap<String, Vec<Cand>>,
    sents: &[&conll::Sentence],
    memory: &Memory,
    leave_one_out: bool,
) -> Vec<Example> {
    let mut examples = Vec::new();
    let (mut covered, mut words) = (0usize, 0usize);
    for s in sents {
        let forms: Vec<String> = s.tokens.iter().map(|g| g.form.clone()).collect();
        let mut cands = Vec::new();
        let mut correct = Vec::new();
        for g in &s.tokens {
            let base = cache
                .entry(g.form.clone())
                .or_insert_with(|| tagger::candidates(an, &Memory::default(), &g.form, None))
                .clone();
            let held = leave_one_out.then_some((g.lemma.as_str(), g.tag));
            let with_memory = tagger::candidates(an, memory, &g.form, held);
            let mut c = base;
            if c.iter().all(|x| x.src == tagger::Source::Guess) {
                c = with_memory;
            } else {
                for m in with_memory {
                    if m.src == tagger::Source::Memory
                        && !c.iter().any(|x| x.lemma == m.lemma && x.tag == m.tag)
                    {
                        c.push(m);
                    }
                }
            }
            let ok: Vec<usize> = (0..c.len())
                .filter(|&k| tagger::is_correct(eq, &c[k], &g.lemma, &g.tag))
                .collect();
            if !is_punct(g) {
                words += 1;
                covered += usize::from(!ok.is_empty());
            }
            correct.push(ok);
            cands.push(c);
        }
        examples.push(Example {
            forms,
            cands,
            correct,
        });
    }
    eprintln!(
        "{} sentences: gold analysis among candidates for {:.2}% of words",
        sents.len(),
        100.0 * covered as f64 / words.max(1) as f64
    );
    examples
}

fn eval(path: &str, gold_tags: bool) -> io::Result<()> {
    let sents = conll::read(&std::fs::read_to_string(path)?);
    let pl = Pipeline::load()?;
    let eq = Equivalences::load(&grammar_dir());
    let (mut words, mut lemma, mut tag, mut pos, mut uas, mut las, mut oracle) =
        (0usize, 0, 0, 0, 0, 0, 0);
    let mut by_rel: HashMap<String, (usize, usize)> = HashMap::new();
    let mut coord_err: HashMap<String, usize> = HashMap::new();
    let mut confusion: HashMap<String, usize> = HashMap::new();
    let mut by_src: HashMap<String, (usize, usize, usize)> = HashMap::new();
    for s in &sents {
        let forms: Vec<String> = s.tokens.iter().map(|g| g.form.clone()).collect();
        let mut out = pl.analyse(&forms);
        if gold_tags {
            // Parse from the treebank's own lemmas and tags (parser upper bound).
            let mut nodes = vec![Node::root()];
            for g in &s.tokens {
                nodes.push(Node {
                    form: tagger::lower(&g.form),
                    lemma: g.lemma.clone(),
                    tag: g.tag,
                });
            }
            let (heads, rels) = pl.parser.parse(&nodes);
            for (i, w) in out.iter_mut().enumerate() {
                w.head = heads[i + 1];
                w.rel = rels[i + 1].clone();
            }
        }
        for (g, w) in s.tokens.iter().zip(&out) {
            if is_punct(g) {
                continue;
            }
            words += 1;
            let lem = eq.same(&w.lemma, &g.lemma);
            lemma += usize::from(lem);
            tag += usize::from(lem && w.tag.matches_gold(&g.tag));
            let gp = g.tag.get(0);
            let wp = w.tag.get(0);
            pos += usize::from(
                gp == wp
                    || matches!(
                        (gp, wp),
                        (b'n', b'a') | (b'a', b'n') | (b'a', b'p') | (b'p', b'a')
                    )
                    || (b"dgc".contains(&gp) && b"dgc".contains(&wp)),
            );
            oracle += usize::from(lem || w.alternatives.iter().any(|(l, _)| eq.same(l, &g.lemma)));
            let e = by_rel.entry(g.rel.clone()).or_insert((0usize, 0usize));
            e.0 += 1;
            e.1 += usize::from(w.head == g.head);
            let src = s.id.split(':').next().unwrap_or("").to_string();
            let e = by_src.entry(src).or_insert((0usize, 0usize, 0usize));
            e.0 += 1;
            e.1 += usize::from(w.head == g.head);
            e.2 += usize::from(w.head == g.head && w.rel == g.rel);
            if g.rel == "COORD" && w.head != g.head {
                let desc = |h: usize, rel: bool| -> String {
                    if h == 0 {
                        return "ROOT".into();
                    }
                    let t = &s.tokens[h - 1];
                    if rel {
                        format!("{}:{}", t.tag.get(0) as char, t.rel)
                    } else {
                        format!("{}", t.tag.get(0) as char)
                    }
                };
                *coord_err
                    .entry(format!(
                        "{} gold {} → pred {}",
                        g.lemma,
                        desc(g.head, true),
                        desc(w.head, false)
                    ))
                    .or_insert(0usize) += 1;
            }
            if w.head == g.head && w.rel != g.rel {
                *confusion
                    .entry(format!("{} → {}", g.rel, w.rel))
                    .or_insert(0usize) += 1;
            }
            if w.head == g.head {
                uas += 1;
                las += usize::from(w.rel == g.rel);
            }
        }
    }
    let pc = |n: usize| 100.0 * n as f64 / words as f64;
    if std::env::var("EPOS_BY_REL").is_ok() {
        let mut v: Vec<_> = coord_err.iter().collect();
        v.sort_by_key(|x| std::cmp::Reverse(*x.1));
        for (k, n) in v.iter().take(25) {
            println!("coord {k:50} {n}");
        }
        let mut v: Vec<_> = by_rel.iter().collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1 .0 - x.1 .1));
        for (r, (n, ok)) in v.iter().take(20) {
            println!(
                "{r:12} {n:6} heads right {:.1}%  errors {}",
                100.0 * *ok as f64 / *n as f64,
                n - ok
            );
        }
        let mut c: Vec<_> = confusion.iter().collect();
        c.sort_by(|a, b| b.1.cmp(a.1));
        for (k, n) in c.iter().take(20) {
            println!("label {k:28} {n}");
        }
    }
    println!(
        "sentences {}  words {} (punctuation excluded)",
        sents.len(),
        words
    );
    println!(
        "lemma (normalised)     {:.2}%   (oracle: correct lemma among candidates {:.2}%)",
        pc(lemma),
        pc(oracle)
    );
    println!("lemma + full tag       {:.2}%", pc(tag));
    println!("part of speech         {:.2}%", pc(pos));
    println!("UAS                    {:.2}%", pc(uas));
    println!("LAS                    {:.2}%", pc(las));
    let mut srcs: Vec<_> = by_src.into_iter().collect();
    srcs.sort();
    for (k, (n, u, l)) in srcs {
        println!(
            "  {k:8} {n:6} words  UAS {:.2}%  LAS {:.2}%",
            100.0 * u as f64 / n as f64,
            100.0 * l as f64 / n as f64
        );
    }
    Ok(())
}

fn parse(text: &str) -> io::Result<()> {
    let pl = Pipeline::load()?;
    for s in Pipeline::sentences(text) {
        for (i, w) in pl.analyse(&s).iter().enumerate() {
            println!(
                "{}\t{}\t{}\t{}\t{}\t{}",
                i + 1,
                w.form,
                w.lemma,
                w.tag.as_str(),
                w.head,
                w.rel
            );
        }
        println!();
    }
    Ok(())
}
