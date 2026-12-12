# ADR-010: The reader's library

Status: proposed (M9). The library, reader and audio pipeline are built; iOS tests and accessibility audits pass. Waiting on the first recordings and a try-out on an iPhone.
Date: 2026-12-12

## Context

M9 (PLAN §5.5, D14–D16) adds a Read tab. It shows Greek texts with every word tappable, Epos's translation on request, and the user's recordings.
- **Works (D14):** Homer, the tragedians, Plato, Xenophon, Aristotle, the Septuagint and the New Testament.
- **Ships in the app (D15):** no optional packs. The library counts against the 120 MB download budget.
- **Speed:** a work opens in under 300 ms. A tap on a word needs no tagging on the phone.

## Decisions

### 1. Sources

All pinned by commit in `tools/library/fetch.sh`. Licences are in `data/sources/LICENSES.md`, "Library texts".

| Source | Works | Licence |
|---|---|---|
| Perseus canonical-greekLit | Homer, Aeschylus, Sophocles, Euripides, Plato, Xenophon, most of Aristotle | CC BY-SA 4.0 |
| First1KGreek | The Septuagint (Swete); Aristotle works missing from Perseus | CC BY-SA 4.0 |
| Nestle 1904 (biblicalhumanities) | The New Testament | Text public domain; markup CC BY-SA 4.0 |

- **The New Testament is Nestle 1904, not Perseus's Westcott–Hort.** Nestle 1904 is the base of most modern editions and is well maintained.
- **The eliranwong LXX is rejected:** it is GPL-3.0.
- `library/works.toml` lists the 215 works with English titles. Two Aristotle variant texts and the combined Nestle file are left out as duplicates.

### 2. Extraction

`tools/library/extract.py` reads the TEI. Each work's deepest `cRefPattern` gives its citation units: book and line, chapter and section, or Stephanus page.
- **Marks:** recorded at character offsets inside units: paragraphs, Stephanus and Bekker pages and lines, and drama speakers.
- **Dropped:** notes, apparatus, headings and deletions. `<choice>` takes the corrected or regularised reading.
- **Nestle XML:** gives paragraphs and verses.
- **Result:** 3.0 million words in about 4 s.

### 3. Tagging at build time

`core/epos-ffi/examples/library.rs` tags every word in context with `Pipeline::tag`, which runs the tagger without the parser.
- **Splitting:** text is cut into sentences at `. ; · !`. Verse with no stops is cut every 60 words.
- **Speed:** 3.0 million words in 21 s on 4 cores.
- **Not parsed:** dependency parsing runs at about 350 words/s, which would take hours. The reader only needs lemma and tag, and passage translation parses on the phone, one sentence at a time.
- **Treebank annotations (PLAN §5.5):** `--treebank` gives library sentences that the treebanks annotate their hand annotation. See §4a.

### 4. Tagger fixes found by the library

Tagging whole texts showed lemma errors that predate M9:
- ἐν was given as epic ἔν.
- καὶ and Ἰσραὴλ kept their grave accent as lemmas.
- ποῦ became πού, because the treebanks lemmatise it so 29 times out of 40. The translation then said "somewhere" for "where?".

The rules now:
- An analysis that matches the form only without its accents loses to one with the same tag that matches exactly. The same rule applies to lemmas remembered from the treebanks.
- Of one form and tag, only the lemma the treebanks give most often is remembered.
- Lemmas are cited with an acute.

On the held-out test split, with models retrained on the current code and morphology:

| | M7 (README) | old models, today's morphology | retrained with the fixes |
|---|---|---|---|
| lemma | 97.4% | 95.95% | 97.41% |
| lemma + tag | 91.7% | 90.29% | 91.64% |
| UAS / LAS | – / 63.8 | 71.60 / 63.84 | 71.90 / 64.21 |

The middle column is not a clean "before". Those models were trained before today's lexicon corrections changed the morphology, so they were stale. The fixes are justified by the specific errors above, not by a net gain: overall accuracy is back at the M7 level.

The regression suite is unchanged.

### 4a. Treebank annotations in the library

- **Inputs:** the training and development files only (`attic.dev.conll`, `other.conll`). The held-out test sentences are interleaved with training sentences in the same documents (Anabasis, Crito, Euthyphro), so whole works can't be marked. The builder refuses any path naming the test split, and test sentences keep the engine's analysis.
- **Matching:** each treebank sentence of four or more words is matched word for word against the library's word stream, folding accents, breathings and case. It must be found at exactly one place.
  - 4,546 of 29,878 sentences match, covering 72,060 words. Most treebank texts (Thucydides, the orators, Polybius) are not in the library.
  - 54 sentences match more than once and are skipped.
- **Tags stay in the engine's notation:** the treebanks' tag conventions differ from the engine's, and the Word Inspector matches the engine's. So a word takes the engine candidate that agrees with the treebank, judged as training judges agreement. Preference order:
  1. the treebank's exact lemma (δίκαιος, not the name Δίκαιος);
  2. then the analyzer's own reading;
  3. then the treebank's exact tag.
- **Lemma changes:** a word may change lemma only to one the analyzer derives from the form. This keeps treebank slips out (ἂν lemmatised ἐν, 19 times).
- **Result:** 3,202 analyses change, 4.4% of the matched words, in line with the tagger's error rate. Most are article gender and case (τῶν neuter, not masculine), pronoun readings, and a few lemma conventions (δεῖ under δέω, comparatives under their positive). 345 words have no agreeing candidate and keep the tagger's analysis.
- **Known leftover:** Κύρου lemmatised Κύρης, five times. It is a slip in the treebank that the analyzer can also derive.

### 5. File format

One file, `grammar/build/library.bin` (layout in `core/epos-ffi/src/library.rs`):
- `EPOSLIB1`, then a JSON index of works with each section's offset and length.
- One section per work: per unit, the citation, text, marks and one analysis id per word, as varints.
- A table of the 203,156 distinct (lemma, tag) analyses.
- **Opening a work** seeks to its section and reads only that. Nothing is memory-mapped or loaded whole.
- **Analysis ids** follow the word tokens of `tokenize`, so the file stores no token offsets. The engine re-tokenizes a page when it serves it.
- **Text normalisation:** the builder normalises text piece by piece between marks, so marks keep their offsets.
- **Rejected:**
  - JSON per work: 1.4× larger.
  - SQLite: a new dependency, and nothing here needs queries.

### 6. Engine ops

- `library`: the works list (id, author, title, citation levels, units, words).
- `read` `{work, from, count}`: units with citation, text and marks, and each word's position (UTF-16, as Swift strings count), lemma and tag.
  - A page stops at `count` units or once it has 4,000 words, whichever comes first. Aristotle's units are whole chapters of up to about 3,000 words.
  - `next` gives the start of the following page.

## Measurements

| | |
|---|---|
| Works / words | 215 / 3,017,976 |
| `library.bin` | 49.0 MB installed; 17.2 MB zip -9 (12.2 MB xz) |
| `library` op | 1.5 ms |
| `read`, first page of the Iliad | 18 ms (cold) |
| `read`, a 4,000-word Aristotle page | 12 ms |

Download estimate: about 75 MB (engine) + 17 MB (library) + about 7 MB (audio) + about 2 MB (reference) ≈ 101 MB, inside the 120 MB budget (D15).

## Spot-check of the tagging

Opening lines of the Iliad, the Apology, the Anabasis, Genesis and the Antigone:
- **Prose and the Septuagint:** nearly every word right.
- **Verse, known weak spots:**
  - Epic forms the analyzer lacks are left as they stand: Πηληϊάδεω, Ἀχιλῆος, κύνεσσιν.
  - Crasis: κἀμῶν was read as κάμον.
  - Some homographs: κάρα as Κάρ, νῷν as νάω, τελεῖ as τέλος.
  - ἄειδε was tagged imperfect, not imperative.
  - φῶς was lemmatised φάος, the treebank convention.

These go to the M9 review batch and the coverage work.

### 7. Reader (iOS)

- **Read tab:** the works by author, with Greek and English names, a filter and Continue reading. The position per work is kept on the phone.
- **Reader:**
  - Each unit is one `Text`, with every word a link. A page of 4,000 words as one button per word would be too heavy, and links stay reachable with VoiceOver.
  - A tap opens the shared Word Inspector, with the tag chosen at build time shown first.
  - Paragraphs and speakers break the text. Page numbers sit inline as small labels, and every fifth line number in verse is part of the line's text, so it scales with Dynamic Type.
  - Pages load as you scroll, with Earlier above.
- **Contents:** books or chapters, ranges of 100 lines, or a typed citation ("1.100", "312b").
- **Translate passage:** off by default and never remembered. It puts Epos's translation under each unit, labelled "Machine translation" (D14).
- **Builds without models (the iOS CI):** these bundle a sample of six works, each word given its first analysis, so the tab can be tested. Real builds use the full library.

### 8. Audio

- **Pipeline:** `audio/README.md`. Masters go in Git LFS. `tools/audio/encode.sh` encodes them to AAC on the Mac, and `tools/audio/check.py` checks names and alignments against the library.
- **Finding recordings:** the app finds them by name (`homer.iliad.1.1-7.m4a`), with no manifest to keep in step.
- **Playback:** Listen appears where a passage starts. A player bar lights each word as it is spoken. With a passage paused, tapping a word starts it from there.
- **Alignment:** a debug-only screen. The reader taps as each word starts, and the timings are shared as JSON for `audio/align/`.

## Open

- Dedupe Plato's page marks: the extractor emits both "328" and "328a" at the same offset.
- The first recordings and their alignment (the owner).
- Reader and audio on an iPhone: scrolling feel on long works, and highlighting during playback.
