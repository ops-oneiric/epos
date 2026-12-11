# ADR-009: Reference: navigation, dictionary and grammar

Status: proposed (M8). The grammar is drafted in full, and the dictionary and navigation are built.
Exit criteria still open: review batches closed, navigation tried on an iPhone.
Date: 2026-12-11

## Context

M8 (PLAN §13.2, D11–D12) turns the translator into a reference work.
- Four sections, with one search and one Word Inspector shared by all.
- A dictionary built from LSJ senses, headline glosses and principal parts.
- A reference grammar close to Smyth's coverage, in original prose, with
  engine-generated tables.
- The M7 accessibility audit leftovers.

## Decisions

### 1. Navigation

- A `TabView` with Translate, Read, Learn and Reference, plus a search tab
  (`Tab(role: .search)`), in the system's floating glass tab bar.
- One `ReferenceRoute` enum (entry, paradigm, chapter, topic) with one
  `.referenceDestinations()` modifier. Every screen pushes values, never
  views. Mixing the two styles in one stack pushed the wrong screen.
- The Word Inspector is one sheet owned by the root view and opened through
  the environment, so any Greek word anywhere can open it.

### 2. Dictionary search

- In the engine (`epos-ffi`, op `search`). The query can be Greek with or
  without accents, Beta Code, transliteration or English.
- Ranking: the lemma itself, then a form of it, then an English meaning,
  then a Greek prefix match, then any gloss, then alternative glosses.
- The index is built on the first query (about 0.4 s on the Linux build
  machine; to be timed on an iPhone). After that a query takes 0–3 ms,
  well under the 50 ms target.
- The search tab shows grammar topics (title matches first, then text
  matches), then dictionary words. It waits 150 ms after the last keystroke and shows "Searching…"
  until the results arrive.

### 3. Grammar source format

- Plain text files under `grammar/reference/<part>/<chapter>/<topic>.md`,
  ordered by name. Each file has a short header (title, Smyth sections,
  linked engine rules, status), then a body in a small block language:
  headings, lists, tables, examples, asides, and `{paradigm lemma | table}`.
- `tools/reference/build.py` turns them into one JSON file for the app, and
  with `--check` runs in CI. It checks titles, that Smyth sections are within
  1–3048 and rising, and that every rule named is a known engine rule.
- An `epos-ffi` test checks that every `{paradigm}` lemma and table title
  exists in the engine.
- Tables are drawn by the engine wherever its forms are right. Where a
  table comes from a Wiktionary form list that is wrong (χαρίεις, αὐτός, ὅς,
  τίς/τις, ὅστις, ὅδε, the τίθημι imperfect, the ἵστημι perfect, the
  contracted comparatives), the topic has a hand-written table instead.
- `grammar/lexicon/corrections.jsonl` fixes such forms in the engine itself,
  one line per lemma with the Smyth section that justifies it (χαρίεσι,
  αὐτό, ὅ τι, the vocative of ὅς, the Attic imperfect ἐτίθην). Later forms
  that Koine texts use (ἐτίθουν, ἕστακα) stay for analysis. Comparatives
  named by another adjective (ἀμείνων, βελτίων) now get the short forms.

### 4. Content

- 176 topics in four parts, following Smyth's order:
  - letters and sounds;
  - inflection;
  - word formation;
  - syntax.
- Each topic cites the Smyth sections it covers. The section numbers were
  checked against the 1920 edition. No Smyth text is copied, and examples
  that Smyth also uses were replaced.
- Topics name the engine rules they explain. "Why?" in Explain and in Check
  my Greek opens the first topic for that rule.
- Every topic is `draft` until you mark it ✓ in a review batch
  (`eval/review/m8-batch-01.md` to `-05.md`, made by
  `tools/reference/review_batch.py`). Corpus examples with citations wait
  for the reader (M9).

### 5. Accessibility

- Contrast is checked exactly by `ContrastTests`, which tests every colour
  pair at a WCAG ratio of at least 4.5, in light, dark and high contrast.
- The audit's screenshot-based contrast and text-detection findings are
  printed as advisories (ADR-008 §6). Every other finding fails the test.
- Sheets open at full height under UI tests: at the medium detent the
  sheet is drawn scaled, which the audit reads as clipped text.

## Consequences

- Grammar text can be edited and reviewed without touching Swift.
- Hand-written tables stay where the engine's table would mix Attic and
  later forms (τίθημι, ἵστημι) or merge two words (ὅς relative and
  possessive, τίς and τις). An Attic-only flag for later forms would let
  the engine draw these too.
- Reviewing 176 topics is the long pole of M8.
