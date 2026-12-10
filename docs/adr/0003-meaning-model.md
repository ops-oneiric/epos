# ADR-003: Meaning model: sense inventory, composition and English realisation

Status: accepted (M2), pending review of batch M2-01
Date: 2026-12-10

## Context

PLAN §8.2–8.5 asks for meanings in three layers:
- a sense inventory with a headline gloss per lemma;
- composition from morphemes for words with no gloss of their own;
- feature → English tables that turn a parsed form into an English phrase.

M2 exit criteria (§13):
- the top 1,000 lemmas are glossed;
- composition gives acceptable meanings on 50 held-out compounds.

## Decision

A new crate, `core/epos-meaning`, sits on top of `epos-morph`.

### Sense inventory (`grammar/meaning/glosses.tsv`)

- **What it holds.** One row per lemma, with these columns:
  - the headline gloss, as an English base form (verbs as bare infinitives, nouns in the singular);
  - alternatives;
  - frames for construction and voice. Voice frames such as `mid: begin (+gen)` and `mid/pass: obey (+dat)` choose the gloss for middle or passive forms; case frames such as `+gen: rule` are kept for M3 syntax.
  - a status: `draft` (written by Claude) or `ok` (checked by the reviewer).
- **Which lemmas.** The 1,000 most frequent lemmas of the dev treebank split, which cover 88.3% of its tokens. The held-out test split was not used.
- **Suppletive lemmas** (εἶπον, ἐρῶ, εἶμι) take the base verb's gloss, because tense comes from the tag.
- **Fallback order:**
  1. curated;
  2. the first gloss on the Wiktionary entry, skipping cross-references such as "synonym of" and "crasis of";
  3. the first translation equivalent in LSJ's first sense (`grammar/lexicon/lsj/senses.jsonl`, from the Perseus LSJ, CC BY-SA 4.0).
- **Not yet split into senses.** Lemmas carry one headline plus alternatives. Choosing between senses from context (selectional preferences, PLAN §8.2) belongs to M3/M4, where the syntax is available.

### Composition (`derive.rs`)

- **When it runs.** A lemma with no gloss from any source is composed from glossed parts. A lexicalised gloss always wins.
- **Each operator** has a semantic label (AWAY/BACK, AGENT, …) and an English template:
  - preverb + verb: a particle after a one-word gloss ("lead away"), or an adverb after a phrase ("run a risk beforehand");
  - privative ἀ(ν)-, only on adjectives and only with a smooth breathing: "not X" for adjectives, "without X" for nouns;
  - εὐ-/δυσ-: "have good X", "with good X", "well X";
  - verb-stem suffixes, with Attic stem alternations undone (δικασ-τής ← δικάζω, πρᾶγ-μα ← πράσσω): -της/-τήρ/-τωρ/-εύς AGENT, -σις/-μός ACTION, -μα RESULT, -τήριον PLACE, -τέος OBLIGATION, -τός PASSIVE;
  - nominal-stem suffixes: -ία/-εια QUALITY, -ικός PERTAINING, -όω MAKE, -εύω BE/ACT AS, -ιον DIMINUTIVE;
  - determinative compounds with the linking -ο- (ψευδο-μαρτυρία), or with a stem vowel before an abstract -ία (ναυ-μαχία).
- **Derivation record.** Every composed sense records its derivation, e.g. `AGENT + βουλεύω (plan)`, so the app can show the learner how the meaning was built.

### Realisation (`realize.rs`, `english.rs`)

- **English morphology.** Verbs: 3sg, past, past participle, -ing, consonant doubling, an irregular table (`grammar/meaning/english-verbs.tsv`) and a list of stative verbs. Nouns: plurals and the indefinite article.
- **Tense × mood × voice → English** (PLAN §8.5):

  | Greek | English |
  |---|---|
  | present | simple present |
  | imperfect | past progressive (simple past for stative verbs) |
  | aorist | simple past |
  | perfect | present perfect |
  | pluperfect | past perfect |
  | future | will |
  | subjunctive, 1st person | "let us" (hortatory) |
  | subjunctive | "(that) … may" (purpose) |
  | aorist subjunctive, 2nd person | "do not …" (prohibition) |
  | optative | "may …" (wish), or "would" with ἄν (potential) |
  | imperative, 3rd person | "let him …" |
  | participle | "-ing", "having …-ed", "about to …" |
  | infinitive | "to …", "to have …" |

  The table produces several readings for a form. Each carries a note ("wish", "with ἄν"), and the first is the default.
- **Voice:**
  - deponents translate actively;
  - the middle uses the lexical middle sense if there is one, otherwise "for oneself";
  - medio-passive forms give both readings;
  - a future middle with no middle sense reads actively (ἔσται, ὄψομαι);
  - perfects with present meaning (οἶδα, ἔοικα) are shifted to the present;
  - impersonals ("it is necessary") take "it" as their subject.
- **Nominals:** case becomes a preposition (gen "of", dat "to/for", voc "O"), and number becomes a plural or "two …". Personal, intensive and demonstrative pronouns, and the article used as a pronoun, have their own tables.

Command-line tool: `epos-gloss WORD…` glosses forms; `epos-gloss --compose` composes held-out lemmas.

## Results (dev treebank, 2026-12-10)

- **Glosses.** The 1,000 most frequent lemmas are glossed, all with status `draft`, waiting for the reviewer's spot-check (batch M2-01 §1, 100 rows).
- **Coverage of held-out lemmas.**
  - There are 5,748 lowercase noun, verb and adjective lemmas outside the curated 1,000.
  - Composition, using only the glosses of their parts, finds a derivation for 2,515.
  - 2,396 of these also have a reference gloss in LSJ or Wiktionary.
- **Automatic agreement.** 44% of the composed glosses share a content word with the reference. This underestimates acceptability: "one who informs" for μηνυτής shares no word with "bringing to light".
- **The 50 held-out items.** The 50 most frequent composable lemmas, stratified by operator, are in batch M2-01 §2 for the reviewer's judgement. 21 of 50 pass the automatic check.
  - Preverb, agent, action and privative compositions read well.
  - Lexicalised compounds fail as expected (περιγίγνομαι "be superior to", χειροτονέω "stretch out the hand"). This is why curated entries must outrank composition, and why the curated list should keep growing by frequency.
- **Realisation.** Batch M2-01 §3 renders 40 treebank tokens from their gold analysis. Of these, 37 have an analysis with the treebank's lemma. Three suppletive lemmatisations differ from ours: ἐρεῖ, ἐροίμην, πρίασθαι.

## Consequences

- **Composition's role.** It is a fallback for rare words. It labels its output as composed, and the app should present it as "probably …" with its derivation.
- **Wider coverage** comes from curating more lemmas (the next 1,000 by frequency) rather than from more composition rules.
- **Choosing between senses** in context, and the frames' case requirements, feed into M3 (syntax) and M4 (Greek → English).
- **Sense splitting.** The TSV format leaves room to split a lemma into several senses once M3 can choose between them.
