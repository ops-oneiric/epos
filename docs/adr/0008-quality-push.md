# ADR-008: Quality push: lexicon gaps, smaller models, regression gate, accessibility

Status: accepted (M7). Coverage and lemma targets met. Full tag accuracy is
0.3 points short (91.7% of 92%). LAS is not met (63.8% of 75%; see §3 and Results).
Date: 2026-12-11

## Context

M7 (PLAN §13.2) is the quality push before beta. It has four deliverables:
- recognition coverage ≥ 98%;
- the top 3,000 lemmas glossed;
- a regression suite in CI;
- an accessibility audit.

The exit criterion is the v1 targets of PLAN §12.1, measured on the
held-out treebank test split:

| Metric | Target |
|---|---|
| Token coverage | ≥ 98% |
| Lemma accuracy in context | ≥ 96% |
| Full tag accuracy | ≥ 92% |
| LAS | ≥ 75% |

Three earlier leftovers were folded in:
- a bundled Greek typeface (Gentium Plus);
- satellite droplets;
- long-press on the keyboard.

The download budget is 120 MB (PLAN §10). Before M7 the bundled assets were
about 82 MB: morphology 25.5, parser 51.9, tagger 3.7 and LSJ 0.9.

## Decision

### 1. Close lexicon gaps from LSJ, not by hand

On the dev split, 2.9% of tokens were unrecognised. Most of those belonged
to lemmas that Wiktionary lacks but LSJ has. Three kinds of entry were
added, all in `grammar/lexicon/supplement/`:

- **Compound verbs** are a preverb plus a Wiktionary simplex.
  `tools/ingest/compounds.py` finds the decomposition, handling elision,
  aspiration and nasal assimilation (ἀπ-, ἀφ-, συμ-, συγ-, ἐγ-).
  `epos-morph/src/compound.rs` expands it at load time, with the augment
  inside the preverb. The data file stays small (1.6 MB rather than the
  14 MB that pre-expanded tables needed).
- **Denominative verbs** in -έω, -άω, -όω, -εύω, -ίζω and -άζω, together
  with their deponents (`tools/ingest/denominal.py`), when no simplex
  exists.
- **Nouns** taken from the training treebanks with their gold genitive and
  gender.

Which LSJ headwords are added is decided by attestation
(`tools/ingest/attest.py`):
- The Perseus canonical Greek corpus has 10.1M tokens. A headword is kept
  only if at least 10 of those tokens analyse to it and to nothing in the
  base lexicon.
- The analyses must also look plausible: at least three word types, with
  no single type above 60% of the tokens.
- The 46 works in the treebank test split are excluded from the corpus.
- 3,852 headwords were kept.

Runtime fallbacks in the analyzer cover spellings rather than words:
- crasis, which needs a coronis (κἀγώ, τοὔνομα);
- later γιν- for γιγν-;
- σσ for Attic ττ;
- movable ν after -σι.

Irregular nouns such as νοῦς, ὀστοῦν and υἱός are listed as table cells
(`nouns-manual.jsonl`).

| Dev split | Before | After |
|---|---|---|
| Recognised | 97.1% | 98.8% |
| Lemma (some reading) | 95.5% | 97.2% |
| Lemma + tag (some reading) | 93.7% | 95.4% |

A generalisation check rebuilt the supplement without any dev lemmas. It
recognised 97.9% of dev tokens, so most of the gain is not fitted to dev.

### 2. Store and model formats sized for the download

The new lexicon tripled the generated forms. To keep the download small,
two formats changed:

- **Morphology store, `EPOSMRF2`.** The entries are stored as columns in
  lexeme order:
  - lexeme ids;
  - surface and morpheme offsets;
  - tag and source ids;
  - lengths.

  Similar bytes sit together, so the file compresses far better. The
  store is 267.5 MB raw and 48.9 MB compressed. The old
  layout would have been 65.5 MB compressed.
- **Tagger and parser models, `EPOSTAG2` / `EPOSPAR2`.** Each record shrinks
  from 12 bytes to 6:
  - the feature hash is folded to 32 bits;
  - the weight is stored as a bfloat16.

  On the parser validation slice (2,988 trees), LAS was 66.22% before and
  66.26% after, so the change cost no accuracy. Pruning small averaged
  weights was measured as well: dropping averaged parser weights below
  0.5 removes 15% of the records at no cost (LAS 66.22). A floor of 1.0
  halves the model but costs 0.3 LAS, and 2.0 costs 1.2. The parser uses
  0.5; the tagger keeps 1e-4. The retrained parser is 25.2 MB (21.3 MB
  compressed), against 51.9 MB at M3.

Compressed for download, the bundled assets come to about 75 MB, within
the 120 MB budget:
- morphology 48.9 MB;
- parser 21.3 MB;
- tagger 2.3 MB;
- LSJ senses 1.3 MB;
- the font.

Installed and uncompressed they take about 306 MB, mostly the 267 MB store.
The store is memory-mapped, so its clean pages can be dropped by the system
and are not charged to the app's memory footprint. Translating 50 Perseus
sections peaks at 45 MB of anonymous memory plus 168 MB of mapped file
pages, against the 250 MB budget. The installed size is the cost of
listing every form; it is the first thing to reduce if it matters on
device (for example, generating rare lexemes' forms on demand).

### 3. The parser: what was tried, and an honest LAS

The parser is the perceptron of ADR-004 (second-order features, a separate
labeler, jackknifed training tags). It was measured with `epos-syntax pexp`,
which trains on 9/10 of the training trees and scores the rest:

| Variant | UAS | LAS |
|---|---|---|
| ADR-004 features | 73.40 | 65.70 |
| + words between head and dependent | 73.59 | 65.87 |
| + second-order label features (kept) | 73.59 | 66.22 |
| + passive-aggressive updates | 73.49 | 65.69 |

On the held-out test split the parser reaches **63.82% LAS**, short of
the 75% target. Feature work on a linear model gives tenths of a point,
not nine points. Published parsers that score higher on Ancient
Greek treebanks use neural encoders pre-trained on large corpora. That is
the likely route to the target, at a cost in size and latency that has to be weighed
against PLAN §10. It is recorded as the open item of M7 and not hidden.
Learners see the effect through the inspector and the rule trace, where a
wrong attachment shows as a visible step that they can question.

### 4. Glosses to rank ~3,000

1,939 headline glosses were added for ranks 1001–2939 of the treebank
lemma frequency list, which excludes names. Each has alternatives and case
frames (`+gen: …`). Spellings follow the analyzer's lexemes. All are
`draft` until reviewed: review batch M7-01 samples every 20th.

### 5. A regression gate in CI

`tools/eval/regress.py` recomputes these metrics:
- English → Greek on the dev set: composed, auto-grammatical, exact, chrF;
- analyzer coverage on the dev treebank: recognised, lemma, lemma+tag;
- the golden translations, when models are present.

It compares each one with `eval/regression/baseline.json`. A drop larger
than the tolerance (0.2 points) fails the run. `--update` only raises
floors.

The CI job "Quality regression" runs on every push:
- the treebank sources are pinned to commits and cached;
- the weekly scheduled run also trains the tagger and parser.

Held-out sets are never used in the gate.

### 6. Accessibility audit

The static review found and fixed the following:

- **Dynamic Type.** Greek text now uses Gentium Plus 6.200 (SIL OFL 1.1,
  bundled unmodified, 0.9 MB) through `Font.custom(_:size:relativeTo:)`, so
  it scales with the text size. The large English text uses text styles
  instead of fixed point sizes.
- **Contrast** (WCAG AA):
  - Secondary text was 4.15:1 on the bubble's shaded rim; now ≥ 4.97:1.
  - The violet used for the "Why?" link and for check notes was 2.18:1 on
    white; a darker `accentInk` gives 5.62:1, and `aetherEnd` stays
    decorative only.
  - Increase Contrast darkens secondary, error and accent colours further.
- **Colour alone.** Underlined words in Check my Greek also speak "error"
  or "note" to VoiceOver. The issue dots are labelled.
- **Targets and labels.** The clear button gets a 44 pt target. The timing
  label reads as words. The droplet canvas stays hidden from VoiceOver, and
  Reduce Motion still stops all droplet animation.

`AccessibilityTests` runs Xcode's `performAccessibilityAudit` on the main
screens and the Reference section, at the default text size and at the
largest accessibility size, in the iOS CI job.

The audit's first runs (M7, and the M8 shell) fixed the following:

- **Clipped text.** Labels that the audit found clipped now keep their full
  height (`fixedSize(horizontal: false, vertical: true)`); single words and
  the timing label keep their full size.
- **Dynamic Type.** List headers and footers use explicit text styles.
- **Wording.** "1 topics" now reads "1 topic".

Two kinds of finding are now reported in the log but do not fail the test:
contrast and "potentially inaccessible text". The audit judges both from
screenshot pixels, and glass, droplets and sheets mislead it. It flagged ink
on mist, which is 17:1, and words that VoiceOver reads correctly. In their
place, `ContrastTests` computes WCAG contrast exactly for every text colour
on every surface it is drawn on:

- light and dark, each with and without Increase Contrast;
- all pairs reach AA (4.5:1);
- the lowest is secondary text on the shaded bubble rim (4.97:1), and error
  orange on mist (4.71:1).

### 7. Keyboard long-press

Holding a vowel or ρ on the Epos keyboard replaces the diacritic strip with
that letter's precomposed forms (ά ὰ ᾶ ἀ ἁ ἄ ἅ ἆ ἇ ᾳ ᾴ ᾷ …). Tapping one
inserts it. VoiceOver offers the same list through an "Accented forms"
action.

Satellite droplets were dropped. After the bubble revision the field
should look calmer, and decorative droplets would undo that.

## Consequences

## Results

Held-out Attic test split: 2,994 sentences and 58,862 words, measured once,
at the end of M7. Models are trained on dev + other (6 tagger epochs, 8
parser epochs).

| Metric | M3 (ADR-004) | M7 | v1 target |
|---|---|---|---|
| Coverage (≥ 1 reading) | — | **98.5%** | ≥ 98% ✓ |
| Lemma in context (normalised) | 96.14% | **97.38%** | ≥ 96% ✓ |
| Lemma + full tag in context | 90.48% | **91.69%** | ≥ 92% ✗ (−0.3) |
| POS | 99.00% | 99.29% | — |
| UAS | 70.85% | 71.57% | — |
| LAS | 62.81% | **63.82%** | ≥ 75% ✗ |
| chrF, 500 Perseus sections | 31.96 | 32.87 | rises each milestone ✓ |

Analyzer readings on the test split:
- some reading has the gold lemma: 96.9%;
- some reading has the gold lemma and tag: 95.0%;
- the in-context oracle has the lemma among its candidates: 98.86%.

The gate's dev scores (English → Greek, coverage) did not move, and all the
golden translations pass with the retrained models.

## Consequences

- Coverage and lemmatisation meet v1. The tag gap is 0.3 points, and the
  analyzer offers the gold lemma and tag for 95.0% of tokens, so the gap is
  in the tagger's choice among readings.
- LAS is the open item of M7, 11 points short. The ADR-004 perceptron has
  plateaued: M7's features add 1.0 point on test. Reaching 75% means a
  different parser, most likely a small neural encoder. That has to be
  weighed against the size and latency budgets, and it is planned as its
  own milestone rather than hidden in this one.
- The installed size (about 306 MB) is within no stated budget but is
  large for a phone app. If the owner's device run shows it matters, rare
  lexemes can be generated on demand.
- Quality can no longer regress silently: every push runs the gate, and the
  weekly run retrains and checks translations.
- 1,939 new glosses and the M7-01 batch wait for the owner's review.
