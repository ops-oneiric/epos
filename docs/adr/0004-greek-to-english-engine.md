# ADR-004: Greek → English engine: tagger, parser, tree-walk generation

Status: accepted (M3); the LAS target is not met (62.8% of 65%; see Results)
Date: 2026-12-10

## Context

PLAN §9 lays out the Greek → English pipeline as layers L0–L5:
- L0: normalisation
- L1: morphology (M1)
- L2: disambiguation
- L3: syntax
- L4: transfer
- L5: English generation

Each layer leaves a rule trace that the learner can open.

M3 exit criteria (§13):
- lemma accuracy ≥ 94%;
- labelled attachment score (LAS) ≥ 65%;
- a baseline chrF on a parallel set.

The engine must run on the device. That rules out large neural models and anything with a GPL licence.

## Decision

Two new crates:
- `core/epos-syntax` covers L0, L2 and L3.
- `core/epos-translate` covers L4 and L5 and provides the `epos translate` CLI.

Both are plain Rust with no dependencies beyond `unicode-normalization`.

### L0: normalisation and tokens (`epos-syntax/src/token.rs`)

- Text is normalised to NFC.
- The Greek question mark (U+037E) becomes `;` and the ano teleia (U+0387) becomes `·`.
- Elision marks stay attached to the token (δ’, ἀλλ’).
- Sentences end at `.`, `;`, `·` and `!`.

### L2: tagger (`tagger.rs`)

An averaged perceptron chooses one (lemma, tag) pair per token from the candidate analyses. Candidates come from three places:
1. the M1 analyser;
2. a memory of forms seen in training. The memory is left-one-out during training, so the model never learns to trust it blindly;
3. for unknown words only, guesses from the 4-character suffix, limited to open-class tags.

Features are the classic ones: word shape, the candidate's tag fields, the two previous decisions, the neighbouring forms, and agreement with the previous article.

Decoding is greedy, left to right.

### L3: parser (`parser.rs`)

A graph-based dependency parser. Hyperbaton gives non-projective trees, and graph-based decoding handles them natively.

- **First-order arc features:** part of speech, case and mood of the head and the dependent; agreement; the head's lemma with the dependent's case (verb and preposition frames); direction and distance; what lies between the two words (verbs, punctuation, coordinators); the two sides of a coordination.
- **Second-order features:**
  - grandparent: head of the head with head and dependent;
  - sibling: the next inner child of the same head.
- **Decoding** starts from the Chu–Liu/Edmonds maximum spanning tree of the first-order scores. Hill-climbing then improves the full second-order score (McDonald & Pereira 2006).
- **Labels** come from a separate multiclass perceptron over the finished tree.
- **Training:** the parser trains on jackknifed (5-fold) predicted tags, so it learns from the kind of tags it will actually see.

The models are binary files in `grammar/models/` (`tagger.bin`, `parser.bin`). They are built by `epos-syntax train` from the dev split; see Data and licences.

### L4/L5: transfer and English generation (`epos-translate`)

The engine walks the dependency tree from the root.

- **Clauses:**
  - subject first (or an English pronoun taken from the verb's person and number), then the verb, objects and adverbials;
  - relative pronouns are fronted;
  - negation uses do-support;
  - ἄν + optative becomes "would".
- **Nominals:**
  - the article becomes "the";
  - a substantival article + participle becomes "the one who …";
  - adjectives go before the noun;
  - genitives become "of …";
  - datives become "to/for …";
  - prepositions take the gloss of the case frame they govern (e.g. `+gen: from`).
- **Participles** are attributive, circumstantial ("…ing") or genitive absolute ("with …").
- **Infinitives:** an accusative + infinitive becomes "that …" or "to …".
- **Coordination:** the coordinator heads the conjuncts (AGLDT style). It becomes "and", "but", "or" or "nor", and "for" for γάρ.
- **Particles** such as μέν, γε, δή and τε are dropped from the English. They stay visible in the trace.
- **Unknown words** are printed as `[form]`.
- **Proper names** with no gloss are transliterated (Κῦρος → Cyrus).

Every decision is a `Step { rule, words, note }`. `epos translate --trace` prints the steps, and `--words` prints the tagged and parsed words.

## Results

Scores are on the held-out Attic test split: 2,994 sentences, never used for training or gap filling.

| Metric | Score | Target |
|---|---|---|
| Lemma (normalised) | **96.14%** (oracle 97.81%) | ≥ 94% ✓ |
| Lemma + full tag | 90.48% | — |
| POS | 99.00% | — |
| UAS | 70.85% | — |
| LAS | **62.81%** | ≥ 65% ✗ |
| chrF (500 Perseus sections) | **31.96** | baseline ✓ |

The final models are trained on the Attic dev split plus 17,724 sentences of non-Attic prose (6 tagger epochs, 8 parser epochs). Training takes about 16 minutes, evaluation 11 seconds, and translating the 500 sections 9 seconds.

**The LAS target is not met; the gap is 2.2 points.** The remaining errors are mostly about scope: which words a coordinator (καί, δέ, ἀλλά) joins, and where particles and adverbs (AuxY, AuxZ) attach. They are spread over many patterns, so no single rule fixes them. M4 starts from this baseline. The size of the parser model (55 MB) also has to come down before it ships: weights can be pruned and stored at lower precision.

### Experiments behind the parser design (test LAS)

| Change | UAS | LAS |
|---|---|---|
| First-order, gold tags | 66.08 | 56.62 |
| First-order, predicted tags | — | 59.82 |
| + grandparent features | 69.34 | 60.64 |
| + jackknifed training tags | 69.34 | 60.64 |
| − lemma-pair template (ablation) | 67.23 | 58.70 |
| − full-tag-pair templates (ablation) | 67.76 | 59.05 |
| − context templates (ablation) | 65.36 | 57.01 |
| + sibling features | 70.16 | 61.59 |
| + label features (voice, own children, form, distance) | 70.16 | 61.93 |
| + non-Attic prose (17.7k sentences), sibling features | 70.85 | 62.50 |
| all of the above (final) | 70.85 | **62.81** |
| all of the above, 12 parser epochs | 70.51 | 62.42 |

Gold tags do not help, so tagging is not the bottleneck. The largest error classes are:
- **Coordination:** the coordinator's own head is right only about a third of the time.
- **Label confusions:** ADV ↔ OBJ and SBJ → OBJ.
- **Annotation style:** the two sources differ in their AGLDT conventions. Gorman scores higher than the older AGDT files.

## Data and licences

- **Training data** is the Attic dev split of AGLDT (CC BY-SA 3.0) and the Gorman trees, plus non-Attic prose from both (`other.conll`). Sentences sharing six words in a row with the test split are dropped from it.
- **Gorman licence:** the repository's README mentions CC BY-NC-SA 4.0, but its `TREEBANK LICENSE` file is CC BY-SA 4.0 (and the Zenodo snapshot says CC0). The project owner confirmed CC BY-SA 4.0 (2026-12-10), as already recorded in `data/sources/LICENSES.md`. Models trained on it can ship under CC BY-SA 4.0 with attribution.
- **Model binaries** are not committed. They are rebuilt with `epos-syntax train` (about 16 minutes; see tools/eval/README.md). Tests that need them are skipped when they are missing.
- **Parallel set:**
  - The English of the 500-section parallel set comes from Perseus translations (CC BY-SA).
  - It is extracted to `data/build/parallel/` and used only for evaluation. It is never shipped.
  - Sections that share a five-word run with either treebank are excluded.

## Consequences

- The rule trace is the explanation the learner sees. Each rule is small and can be tested.
- Parser errors flow straight into the English, so improving LAS is the main lever for the G→E quality targets in M4/M5. Next steps:
  - a coordination transform for training;
    - label features from verb frames.
- The chrF baseline is low. It is the starting point that M4 work will be measured against.
