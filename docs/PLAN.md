# Epos: Design & Development Plan

> **Epos** (ἔπος, "word, utterance, song") is a device-native translator between Ancient Greek and English.
> It runs entirely on the phone: no server, no account. The interface is minimal, light and fluid.
> Underneath is a transparent, rule-based linguistic engine built up from morphemes.

Status: **Draft v0.1**, for review. Open questions are collected in [§14](#14-open-questions). Assumptions made until those are answered are marked **[A]**.

---

## Contents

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

**Target users [A]:** (1) students of Greek, from beginner to university level; (2) self-learners and readers of classics; (3) clergy and seminarians (Koine); (4) researchers who want a quick parse.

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
- English → Ancient Greek: words, phrases, simple-to-moderate sentences.
- Dialects: **Attic** (default), **Koine** and **Homeric/Epic** as switchable profiles for analysis. Generation in Attic first.
- Input: polytonic keyboard, Beta Code, Latin transliteration, paste.
- Word inspector: lemma, morphemes, parse, dictionary senses, paradigm table.
- History and favourites, stored locally.

**Later (v1.x / v2)**
- Camera OCR of printed polytonic text.
- Metrical scansion (dactylic hexameter, iambic trimeter).
- Audio pronunciation (restored Attic / Erasmian / Modern), with selectable system.
- Other dialects (Ionic, Doric, Aeolic) and Mycenaean (out of scope realistically).
- iPad split view for reading alongside a text; macOS.

**Non-goals**
- Modern Greek translation.
- Cloud accounts or social features.
- Literary-quality verse translation (the app may offer a "fluent" mode, but it is not a poet).

---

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

```
Home (Translate)
 ├─ Direction toggle  (Ἑλληνική ⇄ English)
 ├─ Input droplet     (keyboard / Beta Code / transliteration / paste)
 ├─ Output droplet    (translation; literal ⇄ fluent slider)
 │    └─ Word Inspector (sheet)
 │         ├─ Morpheme split view
 │         ├─ Parse + lemma + senses
 │         └─ Paradigm table
 ├─ History (swipe up)
 └─ Settings (dialect, pronunciation, input method, appearance)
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

### 8.4 English realisation tables (feature → English)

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

### 9.4 Rules alone, or rules plus a small model? (decision needed)

A purely rule-based system will be **excellent at word-level parsing and literal translation** and **brittle at fluent sentence-level English**, especially for poetry, idiom and long periodic sentences. Recommended (**[A]**, pending your answer in §14):

- **Rules are the backbone and the source of truth** (Phases A–C as above). They are always used for analysis, inspection and constraints.
- **A small on-device neural component is optional and constrained.** For example, a ~100–300M-parameter encoder–decoder, quantised to 4-bit (≈60–150 MB), trained on aligned Greek–English parallel text. It is used only to *rerank or smooth* rule-generated candidates, and is never allowed to contradict hard constraints (lemma, case roles, negation, tense).
- A user setting, "Strictly rule-based", disables it entirely.

This preserves explainability and gives noticeably better fluency. It also degrades gracefully: the app is still fully useful if the model is removed.

---

## 10. Technical architecture (device-native)

### 10.1 Platform strategy [A]

**iOS / iPadOS first** (SwiftUI, Liquid Glass, Metal shaders, Core ML), then **Android** (Jetpack Compose, AGSL, LiteRT/ONNX). The linguistic engine is a shared **Rust core** so it is written once.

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
| Sentence with neural rerank | < 600 ms on A15 / Snapdragon 8 Gen 1 |
| App download (base) | < 120 MB; neural pack as on-demand resource |
| Memory peak | < 250 MB |

### 10.4 Privacy and storage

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
| **First1KGreek / Perseus texts** | TEI texts | Corpus | CC BY-SA |
| **Public-domain translations** (aligned) | Parallel text | Eval references, optional NMT training | PD; check alignment sources |
| **Smyth, *Greek Grammar*** (1920) | Rules | Rule authoring reference | Public domain |

**Implication:** if the app is commercial and closed-source, share-alike data may require the **derived lexicon or database** to be released under the same licence. Options: (a) publish the data layer openly (good for credibility in the classics community), (b) re-author glosses independently, (c) use only permissive sources. See §14 Q5.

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
| G→E translation | Human adequacy & fluency (1–5) | 200 sentences, 3 classicists | Adequacy ≥ 4.0, fluency ≥ 3.5 |
| E→G | Grammaticality (expert) | 200 sentences | ≥ 90% grammatical |

### 12.2 Test pyramid

- **Unit:** every phonological, accent and syntax rule has golden examples and counter-examples.
- **Paradigm tests:** full tables for representative verbs and nouns (λύω, τιμάω, ποιέω, δηλόω, τίθημι, δίδωμι, ἵστημι, εἰμί, οἶδα, λόγος, χώρα, πόλις, βασιλεύς, γένος, …) generated and compared to the standard grammars.
- **Corpus regression:** nightly full-corpus analysis. Coverage and accuracy must not regress.
- **Translation regression:** the fixed test set runs on each PR, with diffs reviewed.
- **UI:** snapshot tests, XCUITest/Compose UI tests for key flows, performance tests on device farm.
- **Accessibility audits** each release.

### 12.3 Expert loop

Retain 2–3 **classicist reviewers** (paid, part-time) to triage unknown words, review glosses, judge translations, and sign off on rule changes that affect >0.5% of the corpus.

---

## 13. Roadmap, milestones & team

### 13.1 Phases (indicative; assumes the team in 13.2)

| # | Milestone | Duration | Deliverables | Exit criteria |
|---|---|---|---|---|
| **M0** | Foundations | 3 wks | Licence review, repo scaffolding, ADRs, design moodboard, tokens v0 | Data sources approved; design direction chosen |
| **M1** | Morpheme inventory (Phase A) | 8 wks | Ingest pipelines, reconciled staging DB, morphotactics + phonology + accent grammar, FST v1, coverage tooling | Coverage ≥ 95% on AGLDT; accent exact ≥ 98% |
| **M2** | Meanings (Phase B) | 6 wks (overlaps M1) | Sense inventory, curated glosses for top 2,000 lemmas, derivational operators, feature→English tables | Top 2k curated; composition works on 100 held-out compounds |
| **M3** | G→E engine alpha | 8 wks | L0–L6 rules-only, tagger, parser, rule trace; Rust core + CLI | Baseline metrics recorded; parse LAS ≥ 65% |
| **M4** | App alpha (iOS) | 8 wks (overlaps M3) | SwiftUI shell, liquid renderer, polytonic input, Word Inspector, history | Internal TestFlight; perf budgets met |
| **M5** | E→G engine | 8 wks | E1–E6, generation from FST, dialect profile (Attic) | Grammaticality ≥ 85% |
| **M6** | Quality push | 6 wks | Coverage ≥ 98%, top 5k curated, optional neural rerank, human eval round | All v1 targets in 12.1 |
| **M7** | Beta & launch (iOS) | 6 wks | Public TestFlight, onboarding, App Store assets, accessibility audit | Crash-free ≥ 99.5%; launch |
| **M8** | Android | 10 wks | Compose app on shared core | Parity with iOS v1 |

**Total to iOS v1:** ≈ 9–11 months with overlap. Android follows ≈ 2–3 months later.

### 13.2 Team [A]

- 1 × **Computational linguist (Greek)**: grammar/FST/rules lead
- 1 × **Rust engineer**: core engine, FFI, performance
- 1 × **iOS engineer** (Metal experience a plus) → later 1 × Android engineer
- 1 × **Product designer** (motion-heavy)
- 0.5 × **Data engineer**: ingestion, pipelines, eval
- 2–3 × **Classicist reviewers** (part-time)
- Optional 0.5 × **ML engineer** for the neural reranker (M6)

### 13.3 Immediate next steps (first two weeks)

1. Answer the open questions (§14).
2. Licence audit of the sources in §11. Decide on open versus closed data.
3. Spike: compile a toy FST for λύω and λόγος with accent rules, in HFST/foma versus a custom Rust FST. Pick a toolchain (ADR-001).
4. Spike: metaball split animation in SwiftUI + Metal at 120 Hz (ADR-002).
5. Font evaluation sheet: render 200 hard diacritic combinations in each candidate font.
6. Draft the rule DSL grammar with 10 example rules (ADR-003).

---

## 14. Open questions

1. **Platforms:** iOS-first (assumed), Android-first, or both at launch? Is iPad/Mac needed for v1?
2. **Rules-only vs. hybrid:** must the engine be *strictly* rule-based, or is a small on-device neural reranker acceptable under rule constraints (§9.4)?
3. **Dialect priority:** Attic as default, plus Koine and Homeric for analysis. Which matters most to your audience, Homer, Plato and the tragedians, or the New Testament?
4. **English → Greek ambition:** is E→G a v1 must-have, or can v1 ship G→E plus the inspector, with E→G in v1.1?
5. **Business model and licensing:** paid, freemium or free/open? This decides whether share-alike data (LSJ, treebanks) can be used as-is and whether the data layer is open-sourced.
6. **Audience:** primarily learners (more pedagogy, paradigms, explanations) or readers (faster, fluent output)?
7. **Pronunciation:** is audio wanted in v1? If so, which system: restored Attic, Erasmian or Modern?
8. **Team and budget:** is there an existing team, or is this a solo or small build? That changes the timeline in §13 substantially.
9. **Design references:** any apps, brands or moodboards you love? Is Apple's Liquid Glass the intended direction, or something more bespoke?
10. **Input scope:** single sentences only, or whole passages and documents (with OCR)?
11. **Name/brand:** "Epos" confirmed? Any existing logo or colour?

---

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
| Scarcity of Greek NLP expertise | Schedule | Engage classicist reviewers early; lean on existing analysers as bootstrap |
| App size | Downloads drop | On-demand resources for neural pack and long-tail lexicon |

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
