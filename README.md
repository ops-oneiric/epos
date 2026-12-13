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

**M5: iOS app alpha** (built; awaiting the first run on the owner's iPhone; see [ADR-006](docs/adr/0006-ios-app.md) and [apps/ios](apps/ios/README.md)).

- The engine compiles to memory-mapped assets: start-up dropped from 8.5 s to about 0.2 s, dirty memory is 78 MB, and the download is about 82 MB compressed.
- A C ABI with JSON requests (`core/epos-ffi`) feeds a SwiftUI app with Greek → English, English → Greek and Check my Greek on one liquid screen.
- The app has Beta Code and transliteration input, a Word Inspector that splits words into morpheme droplets, Explain cards from the rule trace, and on-device history.

**M6: Learner features and fluent mode** (built; the rejection-rate check waits on the owner's iPhone; see [ADR-007](docs/adr/0007-learner-features-and-fluent-mode.md)).

- Grammar notes, with Smyth references, for all 63 rules the engine and checker can cite. A test keeps coverage at 100%.
- A paradigm explorer with grammar-book tables and principal parts, and a vocabulary list grouped by frequency band.
- Fluent English from Apple's on-device model. Each rewrite is validated against the engine's analysis, and the literal stands when anything was lost.
- A polytonic keyboard extension: Greek layout, with diacritics applied to the letter just typed.

**M7: Quality push** (built; the LAS target is not met; see [ADR-008](docs/adr/0008-quality-push.md)).

- Lexicon gaps closed from LSJ: compound and denominative verbs, plus nouns and headwords attested in the Perseus corpus. Held-out coverage is 98.5%, lemma accuracy in context 97.4%, and lemma + full tag 91.7% (target 92%).
- Parser LAS on the held-out split is 63.8% against the 75% target. The linear parser has plateaued; a neural parser is the next step.
- Smaller models (6-byte records, pruning): the parser is 25 MB, down from 52 MB, and the download is about 75 MB compressed.
- 1,939 more headline glosses (to frequency rank ~3,000), a quality regression gate in CI, an accessibility pass (Gentium Plus with Dynamic Type, contrast, VoiceOver labels, audit tests), and long-press accented forms on the keyboard.

**M8: Reference** (in progress; see [ADR-009](docs/adr/0009-reference.md)).

- Four sections (Translate, Read, Learn, Reference) in a floating tab bar, with one search and one Word Inspector shared by all.
- Dictionary search in Greek (with or without accents), Beta Code, transliteration or English; entries with LSJ senses, paradigm and principal parts.
- A reference grammar in Smyth's order: 176 topics on sounds, inflection, word formation and syntax, with engine-drawn tables and Smyth section numbers, in `grammar/reference/` (built by `tools/reference/build.py`). All topics await review (`eval/review/m8-batch-*.md`).

**M9: Reader** (in progress; see [ADR-010](docs/adr/0010-library.md)).

- A library of 215 works and 3.0M words: Homer, the tragedians, Plato, Xenophon, Aristotle, the Septuagint and the New Testament (Nestle 1904), from pinned CC BY-SA sources (`tools/library/`).
- Every word's lemma and tag are worked out at build time (21 s for the whole library). The file is 49 MB installed and 17 MB compressed; a work opens in under 25 ms.
- A Read tab: works by author, a reader where every word opens the Word Inspector, contents and go-to by citation, and Translate passage (off by default, labelled machine translation).
- An audio pipeline for recorded passages (`audio/README.md`): LFS masters, AAC encoding, a debug-only alignment screen, and playback that lights each word.
- Tagger accent fixes found by the library (ἐν, καί, interrogative ποῦ). Held-out lemma accuracy is 97.4%, lemma + tag 91.6%, and LAS 64.2%.

**M10: Learn** (in progress; see [ADR-011](docs/adr/0011-learn.md)).

- 35 lessons in Epos's own order (`grammar/learn/lessons.toml`), each linking its reference topics, with example sentences picked from the library (204 in all).
- Drills the engine deals from its own paradigms: parse a form (four choices, every right parse shown after) or write a form (accents checked separately).
- Translation both ways: 88 original sentences, each Greek answer passing Check my Greek; typed Greek is marked in any word order, with Check my Greek deciding the rest.
- Spaced review of My words, and progress as counts only: lessons done, and words new, in practice or known.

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
| `core/` | Rust workspace: the translation engine (`epos-morph`: morphology and input conversion; `epos-meaning`: glosses, composition, English; `epos-syntax`: tagger and parser; `epos-translate`: English generation and the `epos` CLI; `epos-compose`: English → Greek and Check my Greek; `epos-ffi`: the C ABI for the app) |
| `apps/ios/` | The SwiftUI app (XcodeGen project; build steps in its README) |
| `grammar/` | Paradigm endings and accent flags (`paradigms/*.toml`) the Wiktionary-derived lexicon (`lexicon/wikt/`), LSJ senses (`lexicon/lsj/`) glosses and English tables (`meaning/`) and the English → Greek table and lemma frequencies (`e2g/`) |
| `tools/` | `ios/build-xcframework.sh`, `ios/bundle-assets.sh`, `ingest/kaikki.py` (lexicon), `eval/treebank.py`, `eval/coverage.py`, `eval/review_batch.py`, `reference/build.py`, `reference/review_batch.py`, `eval/parallel.py`, `eval/chrf.py`, `eval/e2g.py`, `ingest/lemma_freq.py` |
| `eval/review/` | Review batches for the expert reviewer |
| `eval/e2g/` | English → Greek sentence sets: `dev.tsv` (development) and `test.tsv` (held out) |
| `data/` | Source ingestion and licence records (`data/private/` is git-ignored) |
| `design/` | The app icon generator |
| `rules/` | Reserved for later milestones (see the plan, §10.2) |

## Licences

Code: Apache-2.0 ([LICENSE](LICENSE)). Linguistic data: CC BY-SA 4.0 ([LICENSE-DATA.md](LICENSE-DATA.md)).
