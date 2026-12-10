# ADR-002: Lexicon source, paradigm data and listed paradigms

- **Status:** Accepted (end of M1)
- **Date:** 2026-12-10
- **Context:** plan §7 (Phase A), §13 (M1); ADR-001

## Decision

1. **The M1 lexicon comes from Wiktionary** (Wiktextract JSONL from kaikki.org, CC BY-SA 4.0), ingested by `tools/ingest/kaikki.py` into `grammar/lexicon/wikt/*.jsonl`. Only Attic templates are used: no `dial`, or `dial=att`. Dialect-prefixed table headers and dialect-only conjugations are skipped.
2. **Principal-part stems are lexical data, not derived.** Wiktionary's `grc-conj` templates give each tense's stems, augmented and unaugmented (ἐλυσ- | λυσ-, ἠγαγ- | ἀγαγ-). We take them as given instead of deriving augment, reduplication and stem changes by rule. Those processes are irregular enough that Wiktionary's hand-checked stems are more reliable than rules, and the rules that matter for the surface (endings, accent, contraction, consonant sandhi) remain ours.
3. **Endings and paradigm structure are data.** `grammar/paradigms/nominal.toml` and `grammar/paradigms/verbs.toml` hold every ending with its accent flags:
   - fixed accent
   - `^`: a long accented ultima takes the circumflex
   - `!r`: recessive unless the lexical accent is on the ending
   - `(ν)`: movable ν

   They also map each Wiktionary conjugation class to the groups of tense/mood/voice sets it generates. The Rust code (`generate.rs`) only applies them.
4. **Listed paradigms where rules do not yet reach.** The following keep Wiktionary's Attic table as a *listed* paradigm (source `table`):
   - verbs in classes with no rules (athematic -μι, `irreg`: εἰμί, φημί, οἶδα, δίδωμι, ἵστημι…)
   - nouns and adjectives whose stem pattern the rules do not recognise (ναῦς, μήτηρ, μέγας, πολύς, ἑκών…)
   - closed-class words (article, pronouns, numerals)

   Listed participles are still declined by rule from their nominative (ὤν → ὄντος…), so the tables need not list every case.
5. **Template overrides are honoured.** The first form given is the main one. Further alternatives are kept as `variant`: recognised in analysis, never used to generate Greek. This handles forms like πόλῃ and πολήων, which Wiktionary lists beside πόλει and πόλεων.
6. **Compound verbs are generated whole** (ἀπάγω has its own entry and stems) instead of being decomposed at runtime. The accent of a compound may not recede past the augment or reduplication (παρεῖχον, ἀπῆγον, προσῆλθον): the syllable after the preverb is a floor for the accent.

## Results (M1 exit)

| Criterion (plan §13) | Target | Result |
|---|---|---|
| AGLDT/Gorman Attic-prose token coverage, held-out test split | ≥ 95% | **95.2%** (dev 95.3%) |
| Accent exact-match against Wiktionary's tables, on forms both produce | ≥ 98% | **99.7%** of 0.91M cells |
| Paradigm fixtures | 30 | **42** blocks, ~320 cells, all passing |

Further detail:

- **Correct lemma:** 93.5% of test tokens (90.7% strictly). Lemma comparison ignores diacritics and treats Attic ττ/ρρ/ξυν- as σσ/ρσ/συν-. The non-strict figure also applies `grammar/lexicon/lemma-equivalences.tsv` (ὑμεῖς ~ σύ, οὐκ ~ οὐ, ἀμείνων ~ ἀγαθός), which records lemmatisation conventions, not errors.
- **Correct lemma and tag:** 91.7% (88.9% strict). Tag agreement treats medio-passive as matching middle or passive, and adverb/particle/conjunction as interchangeable for uninflected words, because the treebanks disagree with each other on that (καί, δέ).

The treebank split comes from `tools/eval/treebank.py`:

- Attic-prose documents of AGLDT v2.1 (Thucydides, Plato, Lysias) and the Gorman trees (Xenophon, the orators, Plato).
- Sentences are deduplicated and hashed so that about 20% go to test.
- Result: 237k dev tokens and 59k test tokens.

Run it with `python3 tools/eval/coverage.py --oracle [--split test] [--misses N]`.

**Size:** 24,197 lexemes; 2.07M generated (form, tag) entries; 1.06M distinct folded keys; **578 KB FST**. The key map is small. The memory cost is the entry list (lemma, tag and morphemes for each form), which M2 must pack into a compact on-disk format before it ships in the app. The jsonl lexicon is 13 MB uncompressed.

## What is still missing (from the misses list)

- **Lexicon gaps.** Words Wiktionary lacks: ἐπειδάν, διαρρήδην, ὁτιοῦν, many proper names (Τίμαρχος, Θεόφημος) and compound nouns (ψευδομαρτυρία, τριηραρχία). The fix is to ingest LSJ and Morpheus stems (planned for M1, moved to M2): their licence terms are settled (data/sources/LICENSES.md), and they add lemmas, not rules.
- **Synthetic perfect subjunctive and optative** (εἰρήκω, -οίην) are not generated. Attic mostly uses the periphrasis, but the forms exist.
- **Invisible augments in compounds.** Where present and imperfect stems look the same (προσήκω), the augment cannot be located and the accent floor does not apply (πρόσηκε instead of προσῆκε).
- **Contracted and syncopated nouns without a declension template** (νοῦς listed as νόος; voc. πάτερ).
- **Ranking.** Elided and unaccented input returns many readings. Choosing among them is the parser's job (M3), but a frequency prior would help the inspector before then.

## Consequences

- To review or correct an ending, edit a TOML file, not Rust. A wrong stem is a Wiktionary correction: fix it upstream and re-ingest, or add a local override (to be added in M2 with the LSJ ingestion).
- `grammar/lexicon/wikt/` is generated. Rebuild it with `python3 tools/ingest/kaikki.py data/sources/raw/kaikki/grc.jsonl .` after downloading the kaikki.org dump. It is committed so that CI and the app build need no network.
- Attribution to Wiktionary contributors is required (CC BY-SA 4.0) and is recorded in LICENSE-DATA.md.
