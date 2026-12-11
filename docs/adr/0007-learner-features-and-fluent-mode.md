# ADR-007: Learner features and fluent mode

Status: accepted (M6). Grammar notes cover 100% of rules (enforced by a
test). The rejection-rate criterion can be measured only on an Apple
Intelligence device; it waits on the owner's run of the in-app check.
Date: 2026-12-11

## Context

M6 (PLAN §13.2) adds five deliverables to the M5 alpha:
- a paradigm explorer;
- a vocabulary list;
- grammar notes for every rule;
- Foundation Models polish (Tier 2) with validation (Tier 3);
- a custom keyboard.

The exit criteria are that validation rejects fewer than 15% of polished
outputs, and that notes cover 100% of rules.

## Decision

### 1. Grammar notes as data, coverage as a test

`grammar/notes/rules.json` holds one note for each rule the engine can cite:
- the 51 trace rules (`L3`–`L5`, `E3`–`E5`);
- the 12 checker rules, keyed `check.<rule>`.

Each note has a title, a short explanation written for Epos and Smyth
section numbers. Every number was checked against the 1920 edition (public
domain; the neelsmith/smyth TEI) for its topic only, and no text was copied.

The `epos-ffi` test `every_rule_has_a_note` scans the engine sources for rule
names, and fails on a rule with no note or a note with no rule. So
"100% coverage" is a property CI keeps true, not a count made once.

The app reads the file directly. It shows a note under "Why?" on each
Explain step and under each Check my Greek issue. Review batch M6-01
(`eval/review/m6-batch-01.md`) lists every note for the owner to check.

### 2. Paradigm tables built in Rust

The `paradigm` op now returns tables as well as the flat form list:
- finite verbs: person × number, for each tense, mood and voice;
- nouns: case × number, for each gender;
- adjectives, pronouns, the article and participles: case and number × gender, for each degree.

Dual cases are merged as grammars print them (n./a./v., g./d.). Verbs also
get six principal parts, with the middle standing in for deponents.

The layout logic lives in Rust (`epos-ffi/src/tables.rs`), where it is
tested. The app only draws it:
- a principal-parts strip;
- a tense picker;
- one card per table, with the form the learner came from highlighted.

The dual is hidden by default, as in Athenaze and most Attic courses.

### 3. Vocabulary by frequency band

The inspect reply carries each lemma's rank in the treebank lemma counts.
The app turns it into a band: top 250, top 1,000, top 5,000 or rarer.

Saving a word records its gloss and the sentence it was tapped in, in
SwiftData, on the device. The list is grouped by band, and swipe actions
mark a word learned or delete it.

A word tapped in a translation opens on the tagger's reading, so the saved
sense is the one in context.

### 4. Fluent mode: Tier 2 and Tier 3

**Tier 2.** This is Apple's on-device Foundation Model, used through
guided generation (`@Generable`, temperature 0.2). It is given:
- the Greek;
- the literal translation;
- the sense chosen for every word.

Its instructions are to change only word choice, articles and word order.
It runs only where `SystemLanguageModel` is available. Elsewhere the toggle
is hidden and Settings says why.

**Tier 3.** This is `epos_translate::validate`, behind the `validate` op.
It checks five things:
- **Content.** Every noun, verb and adjective whose sense the literal used is
  still there: in any inflection (from the M2 English morphology), or as a
  member of a short listed synonym group. Grammatical pronouns (ὅς, αὐτός,
  οὗτος…) are exempt.
- **Negation.** The count of negations is unchanged.
- **Tense family.** Past, present and future are kept. Irregular pasts that
  are identical to their base (let, set) are not taken as evidence of past.
- **Names.** No name is dropped or added.
- **Numbers.** Numbers are unchanged.

The checks are mechanical on purpose, so every rejection has a reason the
learner can read. A rejected rewrite falls back to the literal, with the
reason shown, and is logged in Application Support.

The literal appears at once and the rewrite follows (PLAN §10.3).

**Measuring.** Settings → Fluent mode check runs the 60 Greek sentences of
the E→G development set. The held-out test set is not bundled. The screen
reports:
- the rejection rate against the < 15% target;
- the median time;
- every rejection with its reasons, as text the owner can share back.

### 5. Keyboard extension

`EposKeyboard` uses the standard Greek letter layout, with a strip of
diacritics that apply to the letter just typed. Marks can be typed in any
order; they are put in the order Unicode precomposes, since breathings and
accents share a combining class. Tapping a mark again removes it, and an
accent or breathing replaces another of its kind. Combinations Greek does
not write are refused (ε with a circumflex, ο with an iota subscript).

A word-final σ becomes ς at a space or punctuation mark.

The keyboard asks for no full access. Its composition logic is compiled
into the unit tests.

## Measurements

| Check | Result |
|---|---|
| Rules with notes | 63 of 63 (51 trace, 12 checker); test enforced |
| Smyth sections cited | 78 distinct; all exist and match their topic |
| Literal validated against itself, 60 dev sentences | 0 rejected |
| Hand-written natural rewrites of 15 dev sentences | 0 rejected after the fixes below (6 before) |
| Hand-written unfaithful rewrites (wrong noun, added negation) | rejected |
| Tagger after the name fix (Attic test split) | lemma 96.43% (unchanged), LAS 62.76% (−0.04) |

The six rejections of faithful rewrites were all validator faults, and all
are fixed:
- the possessive 's;
- "let" taken as a past tense;
- ὅς required as content;
- three missing synonym groups.

Writing the validator test also exposed a tagger fault: a lower-case
ἵππον was read as the name Ἵππος, which gave "looks at horse". A form
written in lower case now prefers a common lemma with the same analysis.

## Consequences

- The < 15% criterion is untested until the in-app check runs on the
  owner's iPhone. Simulators have no system model. The synonym groups are
  deliberately small, and the shared report shows which to add.
- Validation is lexical. It catches dropped content, flipped negation and
  tense, and added names. It cannot catch a wrong relation between words
  that are all present ("the horse sees the man"); the trace-backed literal
  remains the reference.
- Some literals are poor ("The wise poet was."; relative clauses). Polish
  often improves them, but the content check can only measure faithfulness
  to the literal, not correctness. G→E quality work continues outside M6.
- The keyboard has no long-press popovers yet; the diacritic strip covers
  every combination. Gentium Plus is still not bundled.
