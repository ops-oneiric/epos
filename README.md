# Epos

Ancient Greek ⇄ English translation that runs entirely on the device. It is built on a transparent morpheme-and-rules engine, with a minimal "liquid whitespace" interface.

- **Design & development plan:** [docs/PLAN.md](docs/PLAN.md)
- **Architecture decisions:** [docs/adr/](docs/adr/)
- **Data licence audit:** [data/sources/LICENSES.md](data/sources/LICENSES.md)

## Status

**M1: Attic morphology** (done; see [ADR-002](docs/adr/0002-lexicon-and-listed-paradigms.md)).

- The engine generates and analyses 24k Attic lexemes from the Wiktionary lexicon, with accents computed by rule.
- On held-out Attic prose from the AGLDT and Gorman treebanks it recognises 95.2% of tokens.
- Its accents agree with Wiktionary's tables on 99.7% of forms.

**M2: Meanings** (built, under review; see [ADR-003](docs/adr/0003-meaning-model.md)).

- Headline glosses for the 1,000 most frequent lemmas, with LSJ and Wiktionary as fallbacks.
- Composition from derivational operators and preverbs for words with no gloss.
- Greek tense, mood, voice, case and number rendered in English (`ἐλύσαμεν` → "we loosened").

**M3: Greek → English engine** (built; see [ADR-004](docs/adr/0004-greek-to-english-engine.md)).

- A tagger chooses each word's lemma and analysis in context (lemma accuracy 96.1% on held-out Attic prose).
- A dependency parser finds the sentence structure (labelled attachment 62.8%; the target is 65%).
- A tree walk turns the structure into English, keeping a trace of every rule: `ὁ ἀνὴρ τὸν παῖδα ἔλυσεν.` → "The man loosened the child.", `τίνα ὁρᾷς;` → "Whom do you see?"
- chrF against published translations: 32.0 (baseline). The models are built from the treebanks; see [tools/eval](tools/eval/README.md).

**M4: English → Greek engine** (built, under review; see [ADR-005](docs/adr/0005-english-to-greek.md)).

- English is parsed by rule into clause frames, words are chosen from the glossary and a curated table, and Greek syntax, inflection, accent and sandhi are all applied by rule: "The slaves loosen the horses." → `οἱ δοῦλοι τοὺς ἵππους λύουσιν.`
- On the held-out 100-sentence set: 98 composed, 97 pass the automatic check, 72 identical to the reference Greek, chrF 89.8.
- "Check my Greek" diagnoses accents, enclitics, movable ν, οὐ/οὐκ/οὐχ, agreement, preposition government and οὐ/μή, and suggests corrections.

```bash
cd core
cargo test
cargo run -q --release --bin epos-morph -- paradigm τιμάω
cargo run -q --release --bin epos-morph -- analyze τιμᾷ ανθρωπου ἐφ’ παρεῖχον
cargo run -q --release --bin epos-gloss -- ἐλύσαμεν ἤρξατο λόγων ἀπήγαγον
cargo run -q --release --bin epos -- translate --trace "ὁ Κῦρος ἔπεμψε τοὺς στρατιώτας."   # needs grammar/models
cargo run -q --release --bin epos -- compose --trace "The farmer did not flee."
cargo run -q --release --bin epos -- check "ὁ ἄνθρωπος ἐστιν ἀγαθός."
python3 ../tools/eval/coverage.py --oracle --misses 30   # needs data/build (see tools/eval)
```

## Layout

| Path | Contents |
|---|---|
| `core/` | Rust workspace: the translation engine (`epos-morph`: morphology; `epos-meaning`: glosses, composition, English; `epos-syntax`: tagger and parser; `epos-translate`: English generation and the `epos` CLI; `epos-compose`: English → Greek and Check my Greek) |
| `grammar/` | Paradigm endings and accent flags (`paradigms/*.toml`) the Wiktionary-derived lexicon (`lexicon/wikt/`), LSJ senses (`lexicon/lsj/`) glosses and English tables (`meaning/`) and the English → Greek table and lemma frequencies (`e2g/`) |
| `tools/` | `ingest/kaikki.py` (lexicon), `eval/treebank.py`, `eval/coverage.py`, `eval/review_batch.py`, `eval/parallel.py`, `eval/chrf.py`, `eval/e2g.py`, `ingest/lemma_freq.py` |
| `eval/review/` | Review batches for the expert reviewer |
| `eval/e2g/` | English → Greek sentence sets: `dev.tsv` (development) and `test.tsv` (held out) |
| `data/` | Source ingestion and licence records (`data/private/` is git-ignored) |
| `rules/`, `design/`, `apps/ios/` | Reserved for later milestones (see the plan, §10.2) |

## Licences

Code: Apache-2.0 ([LICENSE](LICENSE)). Linguistic data: CC BY-SA 4.0 ([LICENSE-DATA.md](LICENSE-DATA.md)).
