# Epos: Design & Development Plan

> **Epos** (ἔπος, "word, utterance, song") is a device-native translator between Ancient Greek and English.
> It runs entirely on the phone: no server, no account. The interface is minimal, light and fluid.
> Underneath is a transparent, rule-based linguistic engine built up from morphemes.

Status: **Draft v0.4**. Core decisions are recorded in [§0](#0-decisions). Remaining questions are in [§14](#14-open-questions). Remaining assumptions are marked **[A]**.

---

## Contents

0. [Decisions](#0-decisions)
1. [Product vision](#1-product-vision)
2. [Guiding principles](#2-guiding-principles)
3. [Scope & non-goals](#3-scope--non-goals)
4. [Design language: "Liquid Whitespace"](#4-design-language-liquid-whitespace)
5. [Experience & screens](#5-experience--screens)
6. [Linguistic engine: overview](#6-linguistic-engine-overview)
7. [Phase A: building the morpheme inventory](#7-phase-a-building-the-morpheme-inventory)
8. [Phase B: associating morphemes with core meanings](#8-phase-b-associating-morphemes-with-core-meanings)
9. [Phase C: rule layers for translation](#9-phase-c-rule-layers-for-translation)
10. [Technical architecture (device-native)](#10-technical-architecture-device-native)
11. [Data sources & licensing](#11-data-sources--licensing)
12. [Quality, evaluation & testing](#12-quality-evaluation--testing)
13. [Roadmap, milestones & team](#13-roadmap-milestones--team)
14. [Open questions](#14-open-questions)
15. [Risks & mitigations](#15-risks--mitigations)
16. [Appendix](#16-appendix)

---

## 0. Decisions

Recorded 2026-12-10. These replace the earlier assumptions throughout the document.

| # | Question | Decision | Main consequences |
|---|---|---|---|
| D1 | Platform | **iOS first** (iPhone; iPad comes free with SwiftUI layouts) | SwiftUI + Liquid Glass + Metal. The engine stays a portable Rust core so Android stays possible later, and so it can be built and tested on Linux. |
| D2 | Engine | **Hybrid**: rules are the source of truth, and a model only polishes wording | §9.4: rule engine → constrained English polish → validation back against the rule analysis. |
| D3 | Dialect | **Attic default** | Attic morphology and accent rules are built first. Koine and Homeric are added later as analysis overlays. |
| D4 | English → Greek | **v1 must-have** | Generation-direction FST, E1–E6 rule layers and an English parser are all on the v1 critical path (§13). |
| D5 | Business model | **Free and open source** | Share-alike data (LSJ, AGLDT, Wiktionary) can be used. Code is Apache-2.0 and the derived data is CC BY-SA 4.0 (§11). No ads, no tracking. |
| D6 | Audience | **Mainly learners** | Literal mode is the default. Every translation can be explained step by step. Paradigms, grammar notes and a vocabulary list are v1 features (§5.4). |
| D7 | Team | **Solo build: you as owner and expert reviewer (advanced Greek reader), Claude as developer** | The roadmap is sequenced rather than parallel (§13). macOS-only steps need your Mac or CI (§10.5). Review leans on automated checks against treebanks (§12.3). |
| D8 | Apple setup | **Mac, Apple Intelligence iPhone and Developer account available** | On-device testing, Tier 2 polish and TestFlight are all possible from M5 on. |
| D9 | Repository | **Existing private repository (`ops-oneiric/epos`), public at beta** | The open-data and community parts of D5 start at the beta (M11). Until then, nothing from the repository is published. |
| D10 | Textbook alignment | **Athenaze** | Glossing priority, grammar-note order and the textbook-level E→G test set follow Athenaze's chapter sequence (see §8.4). |

Recorded 2026-12-11, for the reference, reader and learning features (§5.5):

| # | Question | Decision | Main consequences |
|---|---|---|---|
| D11 | When | **Before the beta**: Reference (M8), Reader (M9), Learn (M10), then beta and launch (M11) | The beta moves from M8 to M11 (§13.2). |
| D12 | Grammar reference depth | **Close to Smyth's coverage**, in original prose | Hundreds of topics, arranged as Smyth arranges his grammar, each citing Smyth sections. Examples come from the bundled texts, found by the engine, not from Smyth. Expert review runs in batches across M8–M10. |
| D13 | Athenaze references in the app | **None.** The Athenaze mapping stays private | Lessons follow Epos's own sequence. This answers §14 Q5. |
| D14 | Text library | **Aristotle, Plato, Homer, Xenophon, the tragedians, the New Testament and the Septuagint.** The Greek text only; Epos's own translation is shown on request, never by default | Koine texts are read with the Attic-trained engine, and non-Attic forms are labelled. Sources are pinned and licence-checked (§11). |
| D15 | Downloads | **Everything ships in the app.** No optional packs | The text library and audio count against the download budget (§10.3). The library is measured first in M9. |
| D16 | Audio | **Whole passages, read by you in restored Attic with pitch accent**, about 5–10 minutes in total, CC BY-SA 4.0. Masters are kept in Git LFS | Recordings use the pipeline in §5.5. This answers §14 Q2. |
| D17 | Learn | **Progress tracking only**: no streaks, goals or badges | |

---

## 1. Product vision

A student, a reader of Homer, or a curious traveller types or pastes a line such as

> μῆνιν ἄειδε θεὰ Πηληϊάδεω Ἀχιλῆος

and the line settles into a translation:

> *Sing, goddess, the wrath of Achilles, son of Peleus*

Every word can be tapped. A tapped word splits into its morphemes: **ἄειδ-ε** → *sing* + 2nd sg. present active imperative. That view shows *why* the translation reads as it does. The reverse direction also works: English in, Greek out, accented correctly and in a chosen dialect.

**Differentiators**

| | Generic MT apps | Epos |
|---|---|---|
| Ancient Greek quality | Poor; often treated as Modern Greek | Purpose-built for Classical, Homeric and Koine |
| Explainability | Black box | Every output traceable to morphemes and rules |
| Privacy / offline | Cloud | 100% on-device |
| Polytonic input | Painful | First-class keyboard, Beta Code, transliteration |
| Aesthetic | Utilitarian | Calm, airy, liquid |

**Primary users (D6):** learners of Greek, from a first-year student working through an Attic textbook (for example Athenaze, Reading Greek, Hansen & Quinn or Mastronarde) to a self-learner reading Plato and Xenophon. Every design choice favours *understanding* a sentence over getting a fast gloss.

**Secondary users:** returning readers of the classics who want a quick parse, and later Koine readers once that overlay ships.

---

## 2. Guiding principles

1. **Explain, don't just output.** Every translation can be decomposed. The engine should never produce something it cannot justify.
2. **Offline by default.** All data and models ship with the app or are downloaded once.
3. **Accuracy over fluency, then fluency.** A correct, slightly literal rendering beats a fluent but wrong one. A fluent mode is layered on top.
4. **Whitespace is a feature.** One primary action per screen. Content first, chrome last.
5. **Underlying forms, derived surfaces.** Store morphemes in their abstract form and compute accents, contractions and sound changes by rule. The same machinery then runs in both directions.
6. **Data provenance everywhere.** Each morpheme, gloss and rule carries a source and a confidence value.

---

## 3. Scope & non-goals

**In scope (v1)**
- Ancient Greek → English: words, phrases, sentences, short passages (~ a paragraph).
- English → Ancient Greek (D4): words, phrases, and simple-to-moderate sentences in Attic. This covers textbook-level constructions: main clauses, all tenses and moods, participles, infinitives, common subordinate clauses and conditionals.
- Dialect: **Attic** (D3) for analysis and generation. Koine and Homeric forms are recognised where the shared inventory covers them, and labelled "non-Attic", but they are not yet fully modelled.
- Input: polytonic keyboard, Beta Code, Latin transliteration, paste.
- Word inspector: lemma, morphemes, parse, dictionary senses, paradigm table.
- **Learner features** (D6, §5.4): step-through explanation, grammar notes, paradigm explorer, personal vocabulary list.
- **Reference, Reader and Learn** (D11–D17, §5.5): a reference grammar close to Smyth's coverage, a dictionary, a library of Greek texts with tap-to-parse, recorded passages in restored Attic, lessons, drills and spaced-repetition review.
- History and favourites, stored locally.

**Later (v1.x / v2)**
- Full **Koine** and **Homeric/Epic** overlays. The New Testament, Septuagint and Homer are in the v1 library (D14), but are read with the Attic engine.
- Camera OCR of printed polytonic text.
- Metrical scansion (dactylic hexameter, iambic trimeter).
- Synthesised pronunciation of any word. v1 has recorded passages only (D16).
- Android on the same Rust core; macOS via SwiftUI.

**Non-goals**
- Modern Greek translation.
- Cloud accounts, social features, ads or analytics.
- Literary verse translation.

## 4. Design language: "Liquid Whitespace"

### 4.1 Mood

Minimal, futuristic, bubbly, liquid. Imagine **a drop of ink in a bowl of milk**: a mostly white field with soft translucent shapes that swell, merge and split. Nothing has hard corners. Motion follows physics: surface tension, viscosity, spring.

On iOS this fits naturally with Apple's **Liquid Glass** material language (iOS 26+). Epos uses the system material for chrome such as the toolbar and direction toggle, and its own *metaball* renderer for content bubbles.

### 4.2 Core visual metaphor: words as droplets

- **Input** is a single large droplet near the vertical centre of a white screen.
- **Translate**: the droplet *stretches and divides* into the output droplet, like cell division.
- **Inspect a word**: the word's droplet *splits into morpheme droplets* (stem, theme vowel, ending), each labelled. Pull one away to see its meaning; let go and it re-merges.
- **Ambiguity**: alternative readings appear as smaller satellite droplets orbiting the main one. Tap to swap.

This makes the morpheme engine *visible*. The brand and the technology tell the same story.

### 4.3 Tokens

| Token | Value [A] | Notes |
|---|---|---|
| `color.canvas` | `#FFFFFF` / dark: `#0B0B0D` | Pure whitespace; dark mode reads as "ink" |
| `color.ink` | `#111114` | Primary text |
| `color.mist` | `#F3F4F7` | Bubble fill (light) |
| `color.aether` | `#7FA7FF → #B8A2FF` gradient | Single accent, used sparingly (active state, morpheme highlight) |
| `color.morph.stem` / `.affix` / `.ending` | 3 desaturated tints | Morpheme colour-coding, AA contrast-checked |
| `radius` | continuous (squircle); bubbles fully round | No sharp corners anywhere |
| `blur.glass` | system material | Toolbars, toggle |
| `space` | 4-pt grid, generous: 24/32/48 margins | Whitespace is the layout |
| `motion.spring` | response 0.45s, damping 0.72 | Default "liquid" spring |
| `motion.split` | 0.6s, metaball threshold animation | Morpheme split/merge |
| `haptic` | soft impact on split, light tick on snap | Tactile liquid |

### 4.4 Typography

- **Greek:** a high-quality polytonic face with full Greek Extended coverage (U+1F00–1FFF) and correct diacritic stacking. Candidates: **Gentium Plus** (OFL), **GFS Didot / GFS Porson** (OFL), **Noto Serif** (OFL). Test each for kerning with breathing and accent combinations and iota subscript.
- **English / UI:** system SF Pro (iOS) / Roboto Flex (Android), light and regular weights only.
- **Scale:** the Greek input is large (28–34 pt). Everything else is quiet. Supports Dynamic Type fully.

### 4.5 Motion & rendering

- Metaballs are rendered with a signed-distance field shader (Metal on iOS, AGSL on Android). They are clamped to 120 Hz on ProMotion and degrade to 60 Hz.
- With **Reduce Motion** on, splits become cross-fades and blobs become static rounded rectangles.
- Battery budget: shaders run only during transitions and are idle otherwise.

### 4.6 Accessibility

- VoiceOver/TalkBack: each morpheme bubble is an accessible element ("stem ἀειδ-, meaning sing").
- Greek is spoken with a configurable pronunciation lexicon, or spelled by letter as a fallback.
- Contrast AA minimum (AAA for body text). Colour is never the only carrier of morpheme type; each type also has a shape or label.
- Full keyboard and Switch Control support. Hit targets ≥ 44 pt.

---

## 5. Experience & screens

### 5.1 Information architecture

From M8, the app has four sections in a floating glass tab bar, plus a search tab. One **Word Inspector** sheet is shared by all of them: every Greek word anywhere in the app can be tapped, and the inspector connects it to the rest.

```
Translate                     (today's home screen)
 ├─ Direction toggle, input and output bubbles, Explain, Check my Greek
 └─ History
Read
 ├─ Library: author → work → book / section
 └─ Reader: Greek text, references in the margin
      ├─ tap a word → Word Inspector
      ├─ long-press a sentence → translate this sentence
      └─ passage menu: Translate passage (off by default), Words to learn first, Play (where recorded)
Learn
 ├─ Today: cards due, next lesson
 ├─ Lessons (Epos's own sequence)
 ├─ Drills: parse, produce, translate both ways
 ├─ My words (the M6 vocabulary list, now with review)
 └─ Progress
Reference
 ├─ Grammar (contents arranged as Smyth's parts)
 ├─ Dictionary
 └─ Paradigms (model words for every class)
Search                        (one field: words, English meanings, grammar topics, citations such as "Il. 1.1")

Word Inspector (sheet, from anywhere)
 ├─ Morpheme split, parse, lemma, senses
 ├─ Grammar topic for this form · Paradigm · Dictionary entry
 ├─ Seen in (passages from the library)
 └─ Add to My words
Settings and attribution: a gear at the top of every section's first screen
```

### 5.2 Key flows

1. **First launch.** A white screen shows one droplet with ἔπος inside. It splits to reveal "word", which is the whole onboarding in one gesture. Then: choose primary use (student / reader / Koine) to set defaults. No sign-up.
2. **Greek → English.** Type, then pause for 350 ms or tap return; the translation morphs in. Live partial results appear for single words while typing.
3. **Word inspection.** Tap any word in either droplet to open a half-sheet with the morpheme split animation, the parse, glossary senses and "show paradigm".
4. **Ambiguity resolution.** Satellite droplets show alternative parses. A tap re-runs the sentence with that reading pinned.
5. **English → Greek.** Type English. The output Greek shows a small dialect chip (Attic). Tapping a word shows *why* that form was chosen, e.g. "aorist because the English simple past is punctual".

### 5.3 Polytonic input

- **Custom keyboard extension** (iOS) / IME (Android): 24 letters plus final sigma. Long-press for vowels with breathing, accent, iota subscript and diaeresis. A *dead-key strip* above the keyboard holds ᾿ ῾ ´ ` ῀ ͅ ¨.
- **Beta Code** (`mh=nin a)/eide qea/`) and **transliteration** (`mēnin aeide thea`) are converted live in the app's own field. Transliteration has no diacritics, so the engine restores accents during analysis.
- **Normalisation:** all input is converted to Unicode NFC, with tonos (U+0301 on Greek and Coptic letters) mapped to oxia equivalents, and stray Latin or Cyrillic look-alike letters repaired.

### 5.4 Learner features (D6)

The app is a translator that teaches. These features are v1 scope, and each one is built on data the engine already produces.

- **Literal by default.** Output starts in literal mode ("the man the child released" → "The man released the child"), and a slider moves it towards fluent English. Learners see the structure first.
- **"Explain" step-through.** A button under any translation plays the rule trace as 4–6 short cards: *find the verb → find its subject → find the object → this construction → choose the English tense*. Each card highlights the relevant words in the Greek droplet.
- **Grammar notes.** Every rule and feature links to a short in-app note written for learners. Notes cite the relevant section of Smyth (public domain) for depth. Writing the notes is part of building each rule (§9.3).
- **Paradigm explorer.** From any word, open the full table of forms, generated live by the FST. The current form is highlighted. A "principal parts" view covers verbs.
- **Vocabulary list.** Save any lemma with the sense seen in context. Lemmas are tagged with frequency band (top 250 / 1,000 / 5,000) so learners know what is worth memorising.
- **Ambiguity as a lesson.** When a form has several readings, the satellite droplets explain *why* the app chose one ("τόν agrees with παῖδα, so it is masculine").
- **Check my Greek** (E→G as feedback). The learner types their own Greek composition. The app parses it, flags agreement, case and accent errors it can detect, and shows its own rendering next to the learner's. This needs no extra engine, only the analyser and a diff view.

### 5.5 Reference, Reader and Learn (D11–D17)

**Grammar reference (M8).**
- Arranged as Smyth arranges his grammar: letters and sounds, inflection, word formation, syntax.
- Each topic has original prose, an engine-generated table where one helps, and examples from the bundled library with citations. A citation opens the reader at that line.
- Each topic cites the Smyth sections it covers, verified against the 1920 edition. No Smyth text is copied.
- The M6 rule notes become topics, and "Why?" in Explain opens the full topic.
- Topics go to you for review in batches of about 25, tracked in `eval/review/`. Every topic is reviewed before the beta.

**Dictionary (M8).**
- Built from LSJ senses, headline glosses, principal parts and word family (what a word is built from, and what is built from it).
- Frequency is counted from the bundled library, and each entry lists a few passages where the word is used.
- Search accepts Greek with or without accents, Beta Code, transliteration and English.

**Library and reader (M9).**
- Greek texts from pinned commits of the open sources in §11.
- Each word's lemma and tag are worked out when the app is built, so tapping is instant on the phone.
- Treebank annotations are used where they exist in the training and development splits. Sentences in the held-out test split get the engine's own analysis, so that split stays untouched.
- Navigation uses standard references: Bekker pages, Stephanus pages, book and line, chapter and verse.
- "Translate passage" puts Epos's translation under each sentence, labelled as machine translation. It is off by default.

**Audio (M9).**
- **Your export from Logic:** one file per passage, WAV at 48 kHz, 24-bit, mono. Loudness about −16 LUFS integrated, true peak −1 dBTP, with about 0.3 s of silence at each end.
- **Names:** files are named by citation, for example `homer.iliad.1.1-7.wav`.
- **Storage:** masters go in `audio/masters/` under Git LFS. A script on the Mac (`afconvert`) encodes them to AAC, 96 kbps mono (`.m4a`), about 0.7 MB a minute. The encoded files are kept in ordinary git, so builds and CI never need LFS.
- **Alignment:** a developer-only screen in the app plays a passage while you tap along with the words. That writes word timings to `audio/align/`, so the reader can light each word as it is spoken. Tapping a word while playback is paused jumps the audio to it.

**Learn (M10).**
- **Lessons:** a sequence of grammar topics. Each lesson links its reference topic, gives examples from the library, and ends with a drill.
- **Drills:** generated by the engine. They are parse this form, produce this form, and translate both ways, with English → Greek marked by Check my Greek.
- **My words:** reviewed with spaced repetition, using a scheduler written for Epos.
- **Progress:** counts of words and topics that are new, in practice or known. Nothing else is tracked (D17), and everything stays on the phone.

---

## 6. Linguistic engine: overview

```
            ┌────────────────────── Knowledge base (built offline) ─────────────────────┐
            │  Morpheme inventory · Sememe/gloss store · Paradigms · Phonological rules │
            │  Accent rules · Syntax/transfer rules · Bilingual lexicon · Stats         │
            └───────────────────────────────────────────────────────────────────────────┘
                     ▲ compiled to compact binaries (FST + SQLite + rule bytecode)
                     │
Greek text ─► L0 Normalise ─► L1 Morph. analysis (FST) ─► L2 Disambiguation ─► L3 Syntax
                                                                                     │
English  ◄── L6 Rank/polish ◄── L5 English generation ◄── L4 Semantic transfer ◄─────┘

English  ─► E1 Parse ─► E2 Semantic frame ─► E3 Lexeme choice ─► E4 Greek syntax ─► E5 Inflect (same FST, run backwards) ─► E6 Accent/sandhi ─► Greek
```

Three phases, as you outlined:

- **Phase A**: collect every valid combination of morphemes (Section 7).
- **Phase B**: associate each morpheme with a core meaning (Section 8).
- **Phase C**: build rules on top of these for accurate translation (Section 9).

---

## 7. Phase A: building the morpheme inventory

### 7.1 A note on "all possible valid combinations of characters"

The goal is to know every valid morpheme and every valid way morphemes combine. This is achievable, but **not by brute-force enumeration of character strings**:

- Polytonic Greek has roughly **24 base letters plus several hundred precomposed letter and diacritic combinations**. Accounting for breathing ×2, accent ×3, iota subscript, diaeresis and length, the glyph alphabet is around 100–250 symbols.
- Even strings of just 6 glyphs over 100 symbols give 10¹² candidates. Almost none are Greek, and verifying each is impossible.

Instead we enumerate **generatively and closed-world**:

1. **Phonotactic character model.** Define the legal *graphemic* inventory: which diacritics may sit on which letters, and the constraints on syllable, onset and coda. This is a small, complete set and serves as the filter for "valid characters".
2. **Morpheme inventory.** Collect stems, affixes and clitics from lexica and analysers (Section 11), stored as **underlying forms** without accents and with markup for contraction and length.
3. **Morphotactics.** Write the grammar of which morpheme slots combine (prefix* – augment/redup – stem – suffix* – theme vowel – ending – enclitic).
4. **Phonological and accent rules.** Turn underlying sequences into surface forms.
5. **Compose** 1–4 into a **finite-state transducer**. Its language *is* the set of all valid combinations, which is finite in practice but in the tens of millions of surface forms. That set is enumerable on demand rather than stored as a flat list.

This gives the completeness you want, provably (the FST's language is exactly the valid set), without the combinatorial explosion.

### 7.2 Morpheme taxonomy

| Slot | Examples | Size estimate |
|---|---|---|
| **Preverbs / prefixes** | ἀνα-, ἀπο-, δια-, ἐκ-, ἐν-, ἐπι-, κατα-, μετα-, παρα-, περι-, προ-, προσ-, συν-, ὑπερ-, ὑπο-, ἀ(ν)- privative, δυσ-, εὐ- | ~30 |
| **Augment / reduplication** | ἐ- (syllabic), lengthening (temporal), Ce- reduplication, Attic reduplication | rules, not lists |
| **Roots / stems** | λυ-, γραφ-, λεγ-/εἰπ-/ἐρ-/ῥη- (suppletive), λογ- | ~40–60k lemmas; ~100k+ stems including principal-part variants |
| **Derivational suffixes** | -της (agent), -σις (action), -μα (result), -ικος, -ιζω, -ευω, -ιον (dim.), -τερος/-τατος | ~150–250 |
| **Tense/aspect/voice markers** | -σ- (future/aorist), -κ- (perfect), -θη- (aorist passive), -θησ- | ~20 |
| **Mood markers** | -ι-/-ιη- (optative), lengthened thematic vowel (subjunctive) | ~10 |
| **Thematic vowels** | ο/ε | 2 (+ contracted variants) |
| **Endings** | nominal (5 cases × 3 numbers × declension classes), verbal (primary/secondary, active/middle, imperative, infinitive, participle) | ~1,500–3,000 underlying endings |
| **Clitics / particles** | -δε, -περ, -γε, τε, ἄν, μέν, δέ, γάρ, οὖν, δή | ~100 |
| **Indeclinables** | prepositions, adverbs, numerals, interjections | ~3–5k |

### 7.3 Data model (per morpheme)

```yaml
id: stem.luo.pres
underlying: "λυ"          # no accent; vowel length marked where relevant: "λῡ" → "lu:"
type: stem
lemma: λύω
pos: verb
principal_part: present
inflection_class: thematic.omega.uncontracted
accent_class: recessive
dialects: [attic, koine, epic, ionic]
sound_flags: []            # e.g. [s_stem, digamma_loss, nasal_infix]
sources: [{lsj: "λύω"}, {morpheus: "lu_w"}, {wiktionary: "λύω"}]
attestations: 4823         # corpus count (Diorisis)
confidence: 0.99
```

### 7.4 Rules that turn combinations into surface forms

Each rule is written as a context-sensitive rewrite compiled into the FST, with unit tests. Examples:

- **Contraction** (α+ε → ᾱ, ε+ο → ου, ο+ε → ου, ε+ε → ει, …), with the accent outcome (circumflex if the first contracting vowel was accented).
- **Sigma behaviour:** intervocalic σ loss (γένεσ-ος → γένεος → γένους); labial/velar + σ → ψ/ξ; dental + σ → σ.
- **Aspiration and Grassmann's law** (θρίξ / τριχός; τίθημι from *θίθημι).
- **Compensatory lengthening** (*λυ-ο-ντ-σι → λύουσι).
- **Preverb elision and assimilation** (ἀπο+ἔχω → ἀπέχω; συν+λέγω → συλλέγω; ἐκ → ἐξ before vowels). The augment goes *after* the preverb.
- **Movable ν**, ἐκ/ἐξ, οὐ/οὐκ/οὐχ: sandhi rules applied at sentence level.
- **Accent** (Section 7.5).
- **Dialect overlays**: Epic (uncontracted forms, -οιο, -φι, optional augment), Koine (decline of the optative and dual, -σαν in imperfect/aorist 3pl). Each is a rule set toggled per profile.

### 7.5 Accent as computation

Accents are **not stored on surface forms**. Each morpheme has an accent class and the accent is computed:

- **Law of limitation:** accent stays on one of the last three syllables. A long final syllable limits it to the last two. Circumflex appears only on long vowels in the last two syllables.
- **σωτῆρα rule:** a long penult under accent with a short final syllable gets a circumflex.
- **Verbs:** recessive, with listed exceptions (certain infinitives, participles, 2nd aorist imperatives).
- **Nouns:** persistent from the lexical position, with case-driven shifts (1st/2nd declension genitive and dative oxytones take a circumflex).
- **Enclitics and proclitics:** sentence-level rules (ἄνθρωπός τις, ἄνθρωποί τινες).

Benefits: one source of truth, correct generation for English → Greek, and **accent restoration** for transliterated or unaccented input.

### 7.6 Build pipeline (Phase A)

```
sources/ (lexica, analysers, treebanks)
   │  ingest/  — parsers per source, normalise to NFC, map tags to a single schema
   ▼
staging DB (Postgres/SQLite)  — morphemes, lemmas, paradigms, provenance
   │  reconcile/ — merge duplicates, resolve conflicts (source priority + corpus votes)
   ▼
grammar/ (lexc + xfst/foma-style rules, or a Python DSL)  — morphotactics + phonology + accent
   │  compile/ — HFST/foma → minimised FST → custom compact binary
   ▼
validate/ — run over every token of the corpora:
             coverage %, unknown-word report, overgeneration sampling
   ▼
artifacts/epos-morph.fst  (+ symbol table, ~10–40 MB target)
```

**Validation loop:** every unrecognised corpus token goes into a triage queue (missing stem? missing rule? typo in the source?), along with a 1-in-N random sample of generated forms reviewed by a Hellenist to catch overgeneration. The loop repeats until coverage targets are met (Section 12).

---

## 8. Phase B: associating morphemes with core meanings

### 8.1 Three kinds of meaning

| Morpheme kind | Meaning representation | Example |
|---|---|---|
| **Lexical (stems)** | A *sense inventory*: core sense + ranked sub-senses, each with English equivalents, domain tags, register, and typical arguments | λυ- → *loosen, release*; ⟶ *ransom* (with gen. of price); ⟶ *destroy, dissolve*; mid. *ransom for oneself* |
| **Grammatical (inflection)** | A *feature bundle* with a mapping to English realisation strategies | -ομεθα → {1pl, middle/passive, present, indicative} |
| **Derivational** | A *semantic operator* applied to the base meaning | -της: AGENT(x) ("one who x-es"); -σις: ACTION(x); -τέος: OBLIGATION(x); ἀ-: NEG(x) |
| **Preverbs** | Spatial/aspectual operator, often lexicalised | κατα- + ἐσθίω → "eat up" (completive) |

### 8.2 The core meaning of each stem

For each lemma:

1. Pull senses from LSJ / Middle Liddell / Wiktionary / Dickinson Core Vocabulary.
2. Cluster them into **2–6 core senses** with a single headline English gloss (the "core meaning") and an ordered list of alternatives.
3. Attach **selectional preferences**: what subject or object types trigger which sense. For example, λύω + γέφυραν → "break up/dissolve"; λύω + παῖδα + gen. price → "release for ransom".
4. Attach **construction frames**: governed cases and prepositions (ἄρχω + gen. "rule"; ἄρχομαι + gen. "begin"; πείθομαι + dat. "obey").
5. Attach **frequency** from corpora and per-author/per-genre priors (Homer vs. NT vs. Plato).

The headline gloss is curated by humans for the ~5,000 most frequent lemmas, which cover ≈90%+ of running text. The long tail is auto-derived, then spot-checked.

### 8.3 Compositional meaning

Word meaning = stem sense ⊕ derivational operators ⊕ grammatical features.

```
ἀ-δικ-ία
 ἀ-     NEG
 δικ-   justice, right
 -ία    ABSTRACT_NOUN
 ⇒ "injustice, wrongdoing"   (lexicalised entry overrides composition when present)
```

**Lexicalisation wins:** if a compound or derivative has its own dictionary entry, that entry's senses outrank the composed meaning. Composition is used for *unseen* words, which is a major strength: the app can give a plausible meaning for a rare compound that no dictionary lists, marked as "composed".

### 8.4 Athenaze alignment (D10)

Athenaze (Balme & Lawall, Oxford University Press) is copyrighted. Its readings, glossary and exercises must **not** be copied into the repository, which will become public. What is used instead:

- **Chapter sequence as metadata.** Each grammar feature and rule gets an `athenaze_chapter` tag recording where Athenaze introduces it (for example "aorist: ch. 11"). The tags come from your own knowledge of the book or a table of contents, not its text. Learner explanations and the Explain cards can then say "you meet this in chapter 11" and avoid assuming grammar a learner hasn't reached yet.
- **Vocabulary priority.** Lemmas the textbook introduces early are glossed and reviewed first. The mapping of lemma → chapter is kept in a **private file outside the public data** (`data/private/`, ignored by git) unless you confirm it can be published.
- **Own test sentences.** The E→G and G→E test sets are written fresh, at Athenaze-level difficulty and in its grammar order. They are never taken from the book.

### 8.5 English realisation tables (feature → English)

| Greek feature | Default English | Alternatives (rule-selected) |
|---|---|---|
| Present indicative | simple present | progressive ("is loosing"); conative imperfect sense |
| Imperfect | past progressive ("was loosing") | habitual "used to"; conative "tried to" |
| Aorist indicative | simple past | English perfect in some contexts |
| Perfect | present perfect | resultative present ("is dead" for τέθνηκε) |
| Pluperfect | past perfect | |
| Future | "will" | "is going to" |
| Aorist subjunctive (hortatory) | "let us …" | |
| Optative (potential + ἄν) | "would / might" | |
| Optative (wish) | "may …!", "if only" | |
| Middle | reflexive / for oneself | lexicalised active-equivalent (deponents) |
| Genitive | "of" | partitive, time-within, absolute, comparison ("than"), separation |
| Dative | "to/for" | instrument ("with/by"), means, manner, time-when, possession |
| Dual | "two …", "both" | |

---

## 9. Phase C: rule layers for translation

### 9.1 Greek → English

**L0. Normalise.** NFC, diacritic repair, punctuation (· = ; or :, ; = ?), elision marks (ἀπ' → ἀπό), crasis expansion (κἀγώ → καὶ ἐγώ, τἀγαθά → τὰ ἀγαθά).

**L1. Morphological analysis.** The FST returns all parses per token, with lemma, features and morpheme segmentation. Unknown tokens fall back to (a) an accent-insensitive lookup, (b) the compositional guesser (prefix + known stem + productive suffix), (c) proper-noun heuristics (capitalised, foreign-looking).

**L2. Disambiguation.** Greek is highly ambiguous (λύσαι aor. opt. 3sg vs. λῦσαι aor. inf./aor. mid. impv.; -ου as gen. sg. vs. mid. impv. λύου). This layer has two parts:
- **Constraint rules (hard):** agreement of article–noun–adjective in case, number and gender; prepositions govern cases; ἄν + optative/indicative; μή with non-indicative.
- **Scoring (soft):** a small statistical tagger, an HMM or averaged perceptron trained on the treebanks (~100 KB–5 MB). It runs fully on-device and is still rule-explainable, since its features are readable.

**L3. Syntax.** A rule-assisted dependency parser:
- Builds case-role frames: subject (nominative + finite verb agreement), objects (governed case from the verb frame), noun-phrase grouping by agreement despite hyperbaton.
- Recognises constructions:
  - genitive absolute; articular infinitive; accusative + infinitive (indirect discourse)
  - circumstantial, attributive and supplementary participles
  - conditionals (simple, future more/less vivid, contrary-to-fact) by mood/tense/ἄν pattern
  - purpose (ἵνα/ὅπως + subj./opt.), result (ὥστε), temporal clauses
  - μέν … δέ correlation; particle chains (καὶ γάρ, ἀλλὰ μήν)
  - attributive vs. predicate position of the article
- Hyperbaton is handled because grouping uses agreement, not adjacency.

**L4. Semantic transfer.** Maps the Greek structure to an interlingual frame: predicate (chosen sense), roles, tense/aspect/mood, polarity, information structure (topic/focus from word order and particles).

**L5. English generation.**
- Reorders into English SVO, places determiners (Greek article ↔ English *the/a/∅*: there are rules for generic, possessive and proper-noun use), and resolves pronoun drop (subject from the verb's person/number).
- Particles: μέν…δέ → "on the one hand…on the other", or just "…but/while" in fluent mode. γάρ → "for". οὖν → "so/therefore". Many particles become tone or punctuation rather than words.
- Participles become clauses: the circumstantial type maps to "when/since/although…" chosen by tense and context, with "-ing" as the literal default.

**L6. Rank and polish.** Generates n-best candidates and scores them with English fluency (a small on-device language model, see 9.4) plus rule confidence. The **literal ⇄ fluent slider** changes this weighting.

### 9.2 English → Greek

- **E1. Parse English** with an on-device dependency parser (small, rule-augmented).
- **E2. Semantic frame**, the same interlingua as L4.
- **E3. Lexeme choice.** Uses the reverse bilingual index (English sense → Greek lemmas), ranked by frequency in the target dialect and genre, with frame compatibility (which case the verb governs).
- **E4. Greek syntax.** Assigns cases from the frames, chooses aspect (English simple past → aorist unless progressive/habitual → imperfect), chooses moods for conditionals and purpose clauses, and applies default word order (with options).
- **E5. Inflect** by running the morphology FST *in generation direction* (lemma + features → surface form). This is why Phase A uses underlying forms plus rules.
- **E6. Accent and sandhi.** Enclitic accent, movable ν, elision (optional), οὐ/οὐκ/οὐχ.

### 9.3 Rule authoring and management

- Rules live in a **declarative DSL**, version-controlled, one rule per file with metadata (id, description, examples, counter-examples, source grammar section such as Smyth §1234).
- Each rule ships with **golden tests** (input → expected output).
- Rules have a **priority/specificity** order. Conflicts are resolved by specificity first, then by explicit priority.
- A **rule trace** is kept for each translation. The Word Inspector and a debug "Why?" panel render it.

### 9.4 Hybrid design (D2)

Rules decide **what** the sentence means. A model helps only with **how** the English reads. The design has three tiers, and each lower tier works without the ones above it.

**Tier 1: rules (always on).** L0–L5 produce a literal translation plus a structured analysis: lemmas, chosen senses, roles, tense/aspect/mood, polarity. Literal mode shows this output exactly as it is.

**Tier 2: constrained polish (fluent mode).** The rule output and its analysis go to a language model with instructions to rewrite the English idiomatically *without changing meaning*.
- **First choice: Apple's on-device Foundation Models framework** (iOS 26+, on Apple Intelligence devices). There is nothing to train or ship, it is fully offline, and it supports guided generation, so the output can be forced into a structured shape. It is available only on newer devices, so it is an enhancement, not a dependency.
- **Fallback (later, if needed):** a small, purpose-trained model (~100–300M parameters, 4-bit, Core ML) trained on aligned Greek–English text and offered as an optional download. This is deferred until Tier 2 quality on Apple's model has been measured.

**Tier 3: validation (always on when Tier 2 runs).** The polished English is checked against the Tier 1 analysis: every content lemma's English sense is still present (or a listed synonym is), negation count matches, the main verb's tense family matches, and no proper nouns were added or dropped. If a check fails, the app shows the Tier 1 output instead and logs the failure locally for debugging.

**For English → Greek** the model is used only in E1: an optional normaliser that rewrites messy English ("gonna", fragments) into plain sentences before rule-based parsing. Greek is always generated by rules and the FST, never by the model, so learners always get grammatical, explainable Greek.

**Settings:** "Fluent polish" (on/off), and "Strictly rule-based", which disables all model use.

## 10. Technical architecture (device-native)

### 10.1 Platform strategy (D1)

**iOS first** (SwiftUI, Liquid Glass, Metal shaders, Foundation Models, Core ML). Minimum target: **iOS 26** [A]. That is required for Liquid Glass and Foundation Models, and keeps a single code path. The linguistic engine is a **Rust core**. That lets the whole engine be developed and tested on Linux and in CI, and keeps Android possible later.

```
┌──────────────────────── App (SwiftUI / Compose) ────────────────────────┐
│ UI · Liquid renderer (Metal/AGSL) · Keyboard ext. · History (SwiftData) │
└───────────────▲─────────────────────────────────────────────────────────┘
                │ UniFFI bindings (Swift / Kotlin)
┌───────────────┴──────────── epos-core (Rust) ───────────────────────────┐
│ normalise · fst (lookup+generate) · tagger · parser · transfer · gen    │
│ rule engine (bytecode VM) · trace · lexicon (SQLite, FTS5)              │
└───────────────▲─────────────────────────────────────────────────────────┘
                │ memory-mapped, read-only assets
┌───────────────┴──────────── Assets ─────────────────────────────────────┐
│ epos-morph.fst · lexicon.sqlite · rules.bin · tagger.bin · [nmt.mlpackage] │
└──────────────────────────────────────────────────────────────────────────┘
```

### 10.2 Repository layout (proposed)

```
epos/
├─ docs/                    # this plan, ADRs, design specs
├─ data/
│  ├─ sources/              # raw downloads (git-lfs or fetched by script; not committed if licence forbids)
│  ├─ ingest/               # Python: per-source parsers
│  ├─ reconcile/
│  └─ curated/              # human-curated glosses, overrides (YAML)
├─ grammar/
│  ├─ morphotactics/        # lexc-style
│  ├─ phonology/            # rewrite rules
│  ├─ accent/
│  └─ dialects/
├─ rules/                   # syntax + transfer + generation DSL, with tests
├─ core/                    # Rust workspace: epos-core, epos-fst, epos-rules, epos-ffi
├─ tools/                   # compiler, validator, coverage reports, rule-trace viewer
├─ eval/                    # test sets, metrics scripts, human-eval protocol
├─ apps/
│  ├─ ios/                  # Xcode project (SwiftUI)
│  └─ android/              # Gradle project (Compose)
└─ design/                  # tokens.json, Figma links, motion specs, icon
```

### 10.3 Performance budgets

| Metric | Target |
|---|---|
| Cold start to interactive | < 600 ms |
| Single-word analysis | < 5 ms |
| Sentence (≤ 25 words) G→E, rules only | < 150 ms |
| Sentence with fluent polish (Tier 2 + validation) | < 1.5 s on supported devices; literal result shown first, then the polished version |
| App download | < 120 MB, with the text library and audio included (D15) |
| Memory peak | < 250 MB |

### 10.4 Development environment (D7)

Most of the work happens where Claude runs (a Linux container): the data pipeline, grammar, FST compiler, Rust core, rules, evaluation, and a command-line `epos` tool for translating from the terminal. Everything that needs Apple tooling goes through one of two routes:

| Task | Where |
|---|---|
| Data ingest, grammar, FST, Rust core, rules, eval, CLI | Linux container + GitHub Actions (Linux) |
| Build the iOS app and the Rust → iOS XCFramework, unit and UI tests | **GitHub Actions macOS runners** (`xcodebuild`), triggered on each push |
| Simulator screenshots for design review | macOS CI, with screenshots uploaded as build artifacts |
| On-device runs, Instruments profiling, keyboard extension testing, TestFlight upload | **Your Mac and iPhone** (Claude can connect to your Mac through Remote Control when needed) |
| Apple Developer account, App Store listing, signing certificates | You |

### 10.5 Privacy and storage

- No network calls in the translation path. Analytics are off by default; opt-in and aggregate-only if added at all.
- History is stored locally (SwiftData/Room) and can be wiped. iCloud sync is optional.

---

## 11. Data sources & licensing

All licences must be **verified before ingestion**. Some are share-alike, which affects whether derived data in the app can be closed. Treat this table as a starting point, not legal advice.

| Source | Content | Use | Licence (verify) |
|---|---|---|---|
| **LSJ** (Perseus digital edition) | ~116k lemmas, senses | Stems, senses | CC BY-SA (Perseus) |
| **Middle Liddell / Autenrieth (Homeric)** | Smaller lexica | Core glosses, Homeric | Public domain text; check digitisation licence |
| **Perseus Morpheus** stem & ending tables | Morphological analyser data | Bootstrap stems/endings | Check (open-source; terms to confirm) |
| **Wiktionary** (Ancient Greek) | Lemmas, inflection tables, etymology | Stems, paradigms, cross-check | CC BY-SA |
| **Dickinson College Core Vocabulary** | ~500 most frequent words with curated glosses | Headline glosses | CC BY-SA |
| **AGLDT** (Ancient Greek Dependency Treebank) | Morph + syntax annotated | Tagger/parser training, eval | CC BY-SA |
| **PROIEL** (NT, Herodotus) | Annotated | Koine/Ionic coverage, eval | CC BY-NC-SA, which may block commercial use |
| **Gorman Trees** | Annotated prose | Parser training | CC BY-SA |
| **Diorisis Corpus** | ~10M words, lemmatised | Frequencies, coverage testing | Check |
| **First1KGreek / Perseus canonical-greekLit** | TEI texts | Shipped library: Aristotle, Plato, Homer, Xenophon, the tragedians (D14) | CC BY-SA 4.0 |
| **New Testament** (Nestle 1904, biblicalhumanities) and **Septuagint** (Swete, via First1KGreek) | Greek text | Shipped library (D14) | Text public domain; Nestle markup and First1KGreek CC BY-SA 4.0 (checked in M9, ADR-010) |
| **Owner's recordings** | Passages in restored Attic | Shipped audio (D16) | CC BY-SA 4.0 |
| **Public-domain translations** (aligned) | Parallel text | Eval references, optional NMT training | PD; check alignment sources |
| **Smyth, *Greek Grammar*** (1920) | Rules | Rule authoring reference | Public domain |

**Licensing plan (D5: free and open):**

- **Code:** Apache-2.0. **Derived data** (morpheme inventory, glosses, rules, compiled FST, lexicon DB): **CC BY-SA 4.0**, published in the repository and inside the app. This is compatible with LSJ, AGLDT, Gorman and Wiktionary.
- **Attribution screen** in Settings lists every source and licence. A `NOTICE` file lives in the repository.
- **Non-commercial sources (PROIEL, CC BY-NC-SA)** are used **for evaluation only** and are never mixed into the shipped data. NC and BY-SA data cannot be combined into one redistributable dataset.
- Every source still gets a licence check before ingestion. That check is recorded in `data/sources/LICENSES.md`.
- App Store distribution of GPL code is problematic, so **no GPL code is linked into the app**. GPL tools (some FST toolkits) may be used only at build time, since their output data is not covered by the GPL. This point gets a check in ADR-001.

---

## 12. Quality, evaluation & testing

### 12.1 Metrics and targets (v1)

| Layer | Metric | Test set | Target |
|---|---|---|---|
| Normalisation | Round-trip exactness | Synthetic + real | 100% |
| Morph analysis | Token **coverage** (≥1 correct analysis) | AGLDT + PROIEL held-out | ≥ 98% |
| | Overgeneration (invalid forms in random sample) | 1k generated forms, expert-judged | ≤ 1% |
| Lemmatisation | Accuracy in context | Treebank held-out | ≥ 96% |
| POS + full morph tag | Accuracy | Treebank held-out | ≥ 92% |
| Dependency parse | LAS | Treebank held-out | ≥ 75% |
| Accent generation | Exact-match | 10k inflected forms | ≥ 99.5% |
| G→E translation | chrF / COMET vs. reference translations | 500 sentences, stratified by author/genre | Baseline set at M3; +X per milestone |
| G→E translation | Human adequacy & fluency (1–5) | 100 sentences, rated by you (§12.3) | Adequacy ≥ 4.0, fluency ≥ 3.5 |
| E→G | Grammaticality (FST re-analysis + your review) | 100 textbook-level sentences | ≥ 90% grammatical |

### 12.2 Test pyramid

- **Unit:** every phonological, accent and syntax rule has golden examples and counter-examples.
- **Paradigm tests:** full tables for representative verbs and nouns (λύω, τιμάω, ποιέω, δηλόω, τίθημι, δίδωμι, ἵστημι, εἰμί, οἶδα, λόγος, χώρα, πόλις, βασιλεύς, γένος, …) generated and compared to the standard grammars.
- **Corpus regression:** nightly full-corpus analysis. Coverage and accuracy must not regress.
- **Translation regression:** the fixed test set runs on each PR, with diffs reviewed.
- **UI:** snapshot tests, XCUITest/Compose UI tests for key flows, performance tests on device farm.
- **Accessibility audits** each release.

### 12.3 Review loop (D7)

You read advanced Greek, so you are the expert reviewer. Quality comes from four sources, cheapest first:

1. **Treebanks as automatic reference.** AGLDT and Gorman provide hundreds of thousands of tokens already parsed by specialists. Every analyser and parser change is scored against them in CI.
2. **Grammar-book paradigms as golden tests.** Full paradigms (from Smyth and standard grammars) are encoded as test fixtures. A rule change that breaks one fails the build.
3. **Your review batches.** Claude prepares small, focused batches in `eval/review/`, each answerable in about 15 minutes:
   - 50 randomly generated forms (catches overgeneration)
   - 30 glosses for one frequency band
   - 20 translations in each direction
   - unknown corpus words grouped by suspected cause

   You mark each item ✓ / ✗ with an optional correction. Corrections become fixtures, so the same error cannot come back.
4. **Community reports after beta (D9).** Once the repository is public, a "report a translation" option in the app opens a prefilled GitHub issue, sent only if the user chooses.

Human-evaluation targets in §12.1 use your ratings on a fixed set of 100 sentences per milestone.

## 13. Roadmap, milestones & team

### 13.1 Working model (D7)

- **Claude:** writes code, grammar, rules and tests; runs ingestion and evaluation; prepares review batches; writes ADRs and progress notes in `docs/`.
- **You:** product owner and reviewer. You make decisions, judge review batches, run things on your Mac and iPhone, and own the Apple account and release.
- **Cadence:** each milestone ends with a short demo (a CLI transcript or simulator screenshots), its metrics, and a go/no-go from you. Work happens on branches with PRs you can read.

### 13.2 Milestones (sequenced for a solo build)

Sizes are relative (S/M/L/XL) rather than calendar estimates, since the pace depends on how often sessions run. The order is chosen so that **something usable exists early**, as a CLI first and an app second.

| # | Milestone | Size | Deliverables | Exit criteria |
|---|---|---|---|---|
| **M0** | Foundations | S | Licence audit, repository scaffold, CI (Linux + macOS), ADR-001 (FST toolchain), ADR-002 (metaball rendering), ADR-003 (rule DSL), design tokens v0 | CI green; a toy FST for λύω/λόγος with accents passes its tests |
| **M1** | Attic morphology (Phase A) | XL | Ingestion of LSJ, Wiktionary and Morpheus tables; reconciled inventory; morphotactics, phonology and accent grammar; FST in both directions; coverage tooling | AGLDT Attic-prose coverage ≥ 95%; accent exact-match ≥ 98%; 30 paradigm fixtures pass. **Done (2026-12-10):** 95.2% test coverage, 99.7% accent, 42 fixtures. LSJ and Morpheus ingestion moved to M2 (ADR-002) |
| **M2** | Meanings (Phase B) | L | Sense inventory; headline glosses for the top 1,000 lemmas (Claude drafts, you spot-check); derivational operators; feature → English tables | Top 1k glossed; composition gives acceptable meanings on 50 held-out compounds. **Built (2026-12-10), awaiting review M2-01:** 1,000 glosses drafted; composition covers 2,515 of 5,748 held-out lemmas; 50-item batch ready (ADR-003) |
| **M3** | G→E engine + CLI | L | L0–L5 rules, tagger, parser, rule trace, `epos translate` CLI | Lemma accuracy ≥ 94%; LAS ≥ 65%; baseline chrF recorded. **Built (2026-12-11):** lemma 96.1% ✓, LAS 62.8% ✗ (2.2 points short; ADR-004), chrF 32.0 recorded |
| **M4** | E→G engine (D4) | L | English parser, E2–E6, "Check my Greek" analysis | ≥ 85% grammatical on the 100-sentence textbook-level set. **Built (2026-12-11):** held-out set 98/100 composed, 97/100 pass Check my Greek, 72/100 identical to the reference, chrF 89.8; 91/100 grammatical on the developer's reading, expert review pending (batch M4-01, ADR-005) |
| **M5** | iOS app alpha | L | SwiftUI shell, Rust XCFramework, droplet renderer, polytonic input field (Beta Code and transliteration), Word Inspector, Explain cards, history | Runs on your iPhone; meets the performance budgets in §10.3 |
| **M6** | Learner features + fluent polish | M | Paradigm explorer, vocabulary list, grammar notes for every rule, Foundation Models polish (Tier 2) with validation (Tier 3), custom keyboard extension | Validation rejects < 15% of polished outputs; notes cover 100% of rules (built: ADR-007; notes 63/63, test enforced; rejection rate measured on device) |
| **M7** | Quality push | L | Coverage ≥ 98%, top 3k glossed, regression suite, accessibility audit | v1 targets in §12.1 met (with the lighter human-eval bar from §12.3) (built: ADR-008; held-out coverage 98.5% ✓, lemma 97.4% ✓, full tag 91.7% ✗ by 0.3, LAS 63.8% ✗; regression gate in CI; audit tests) |
| **M8** | Reference (D11, D12) | XL | Four-section navigation with search and the shared Word Inspector; grammar reference (letters, sounds and inflection reviewed; syntax drafted); dictionary; paradigm sets; the M7 accessibility audit fixes | Navigation reviewed on your iPhone; accessibility audit passes; dictionary search < 50 ms; review batches for letters, sounds and inflection closed (in progress: ADR-009; all 176 topics drafted, search 0–3 ms) |
| **M9** | Reader (D14–D16) | L | Library build from pinned sources, with licence checks; precomputed analyses; reader; passage translation; audio pipeline, alignment tool and playback; size measured | Every listed work present; download ≤ 120 MB; a work opens in < 300 ms; spot-check of library tagging |
| **M10** | Learn (D17) | L | Lessons, drills, spaced-repetition review, progress; syntax topics reviewed | All grammar topics reviewed; drills generated only from forms the engine verifies (in progress: ADR-011; 35 lessons, 204 library examples, drills from engine paradigms, review and counts built) |
| **M11** | Beta & launch | M | TestFlight, onboarding, attribution screen, App Store listing, public repository and data release | Crash-free ≥ 99.5% on TestFlight; App Store approval |

**Critical path:** M1 → M3 → M4. The app work (M5) can start once M3's CLI works, because the Rust API is stable by then.

### 13.3 Immediate next steps

1. Answer the follow-up questions in §14.
2. **M0 in this repository:** scaffold, CI, licence audit, and the toy FST spike (λύω, λόγος, τιμάω with contraction and accents). The spike decides the FST toolchain.
3. The metaball split animation spike runs on macOS CI, with simulator screenshots for you to judge the design direction.
4. Font evaluation sheet (200 difficult diacritic combinations) rendered to an image for review.

## 14. Open questions

**Answered:** see §0 (D1–D10).

**Still open (none of these block M0–M5):**

1. **Minimum iOS version:** iOS 26 (assumed, for Liquid Glass and Foundation Models), or support for older devices without those features? *M5 was built for iOS 26 (ADR-006).*
2. ~~**Pronunciation**~~: answered by D16 (restored Attic with pitch accent, recorded passages).
3. **Design references:** any apps, brands or moodboards you love? Is Apple's Liquid Glass the intended direction, or something more bespoke? *M5 used Liquid Glass for system chrome plus custom metaball droplets (ADR-006); easy to restyle.*
4. **Name/brand:** "Epos" confirmed? Any existing logo or colour?
5. ~~**Athenaze chapter tags**~~: answered by D13 (the mapping stays private, and the app shows no Athenaze references).

## 15. Risks & mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Combinatorial explosion in morpheme enumeration | Build infeasible | Generative FST, not string enumeration (§7.1) |
| Overgeneration (FST accepts non-Greek forms) | Wrong analyses, wrong E→G output | Attestation weighting, expert sampling, "attested only" flag for generation |
| Share-alike licences conflict with closed app | Legal/commercial | Early audit; open data layer or re-authored glosses |
| Rule-based English output stilted | User perception | Literal/fluent slider, optional neural rerank, curated idioms |
| Syntax ambiguity in long periods and verse | Mistranslation | Show alternatives (satellite droplets), confidence display, sentence-length guidance |
| Polytonic rendering bugs across fonts/OS | Broken text | Font evaluation, bundled font, NFC everywhere, snapshot tests |
| Shader animations drain battery or janky | UX | Animate only on transitions, Reduce Motion path, perf CI on devices |
| Scarcity of Greek NLP expertise | Schedule | Lean on existing analysers and treebanks as the bootstrap; invite volunteer reviewers once the repository is public |
| App size | Downloads drop; D15 rules out optional packs | Measured in M9 (ADR-010): the library with its analyses is 17 MB compressed. Total: about 75 MB, plus 17 MB for the library, about 7 MB of audio and about 2 MB of reference, so about 101 MB against a budget of 120 MB. If it goes over, compress the parser model further (21 MB compressed today) before dropping any text |
| Solo build: one reviewer | Undetected errors; reviewer time is the bottleneck | Treebank-driven CI, paradigm fixtures, small review batches, open repository for community reports |
| No local macOS for Claude | Slow iOS iteration | macOS CI builds with screenshots; keep logic in Rust so most work is testable on Linux |
| Foundation Models unavailable on older devices or changes between iOS releases | Fluent mode missing or degraded | Tier 2 is optional; Tier 1 is always complete; validation guards output |
| English → Greek as a v1 must-have lengthens the critical path | Later launch | Scope E→G to textbook-level constructions; widen in v1.x |

---

## 16. Appendix

### 16.1 Worked example (G→E)

Input: **ὁ ἀνὴρ τὸν παῖδα ἔλυσεν.**

| Token | L1 parses (excerpt) | L2 pick | Morphemes |
|---|---|---|---|
| ὁ | article nom.sg.masc | ✓ | ὁ |
| ἀνὴρ | ἀνήρ nom.sg.masc | ✓ | ἀνήρ (3rd decl., irregular stem ἀνδρ-/ἀνερ-) |
| τὸν | article acc.sg.masc | ✓ | τ-ον |
| παῖδα | παῖς acc.sg.masc/fem | ✓ masc (agrees with τόν) | παιδ-α |
| ἔλυσεν | λύω aor.ind.act.3sg | ✓ | ἐ-λυ-σ-ε-(ν) : augment + stem + aorist + ending + movable ν |

L3: subject = ἀνήρ (nom., agrees 3sg). Object = παῖδα (acc., λύω frame: acc.). L4: RELEASE(agent: man[def], theme: child[def]), past, perfective.
L5 → **"The man released the child."** (Alternative sense "ransomed" is suppressed because there is no genitive of price and the voice is active.)

### 16.2 Worked example (E→G)

Input: **"Let us free the city."**
E1/E2: HORTATIVE(1pl, FREE(theme: city[def])). E3: ἐλευθερόω (frame: acc.). E4: hortatory → aorist subjunctive 1pl. E5: ἐλευθερο-σ-ω-μεν → (ο lengthens to ω before σ; recessive accent) → ἐλευθερώσωμεν. Article + noun acc.sg.fem: τὴν πόλιν. Order: object–verb is acceptable; default verb-final.
→ **τὴν πόλιν ἐλευθερώσωμεν.**

### 16.3 Glossary

- **Morpheme:** smallest meaningful unit (stem, affix, ending).
- **Underlying form:** abstract morpheme spelling before sound and accent rules apply.
- **FST:** finite-state transducer. It maps between surface forms and analyses in both directions.
- **Hyperbaton:** separation of words that belong together syntactically (common in Greek).
- **Interlingua:** language-neutral meaning representation between analysis and generation.
- **LAS:** labelled attachment score, the standard dependency-parse accuracy metric.
