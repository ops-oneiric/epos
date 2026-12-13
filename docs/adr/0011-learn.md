# ADR-011: Learn

Status: proposed (M10). Lessons, drills, review and progress are built. Waiting on the iOS CI run, a try-out on an iPhone, and the expert review of the lesson sequence.
Date: 2026-12-12

## Context

M10 (PLAN §5.5, D13, D17) fills the Learn tab.
- **Lessons** follow Epos's own path through the grammar (D13): no textbook's order, names or exercises.
- **Drills** use only forms the engine generates and accepts.
- **My words** are reviewed with spaced repetition.
- **Progress** is plain counts (D17): no streaks, goals or badges. Everything stays on the phone.

## Decisions

### 1. The lesson sequence

`grammar/learn/lessons.toml` has 35 lessons, from the alphabet to conditions and particles. The verb comes early (present active is lesson 2), and the noun declensions alternate with verb tenses. Each lesson has:
- **topics:** ids of reference topics. `tools/reference/build.py` fails if an id is unknown, and so does CI.
- **drill (optional):** lemmas, tag patterns and kinds (`parse`, `produce`).
- **examples (optional):** tag patterns, optional lemmas, and optional filters:
  - `bare`: the word must not follow an article.
  - `with`, `with_tags`: the sentence must hold another word with one of these lemmas or tags, such as ἐάν with a subjunctive or an infinitive with a verb of saying.

A tag pattern has nine positions. Each position is a letter, `.` (any letter), or a class such as `[sp]`. The drills leave out duals.

### 2. Drills (`drill` op)

- **The pool:** every (lemma, tag) cell of the lessons' lemmas whose tag matches a pattern. Forms come from the engine's paradigms; variant spellings are left out. The pool is shuffled with a seed, so a seed always deals the same drill (tests and screenshots use one).
- **Parse items:** a form with four parses: the right one and three wrong ones. The wrong ones are the drilled cells nearest the right one (fewest positions differ). Any cell the same form fills counts as right, so it is never offered as a wrong answer. `also` lists every parse the form has, and the app shows them after the answer (λύω is also present subjunctive).
- **Produce items:** a lemma and a parse; every form of that cell is accepted (λύουσι and λύουσιν).
- **Answer checking (app):** a grave counts as an acute, and spaces and final punctuation are ignored. When only accents, breathings or iota subscript differ, the app says "the letters are right; check the accents" and counts the answer wrong. Latin input is converted as in Translate (Beta Code or transliteration).

### 3. Library examples

`core/epos-ffi/examples/lessons.rs` checks the lessons and writes `build/lessons.json`.
- **Checks:** every topic id, every tag pattern, and every drill lemma (it must be in the lexicon and have forms matching the drill).
- **Examples:** it reads the library (`library::scan`) and picks up to six sentences per lesson.
  - A sentence lies within one unit, has 5–16 words and a finite verb, and holds no brackets or lacuna marks.
  - Order: Xenophon and Plato first, then Aristotle, the tragedians, the New Testament and the Septuagint, Homer last. Within that, sentences with the fewest rare words (outside the library's 1,500 commonest lemmas).
  - At most two from one work. One per lemma when the lesson names no lemmas, otherwise an even share.
  - When a lesson names no lemmas, the commonest irregular and impersonal verbs (εἰμί, φημί, χρή, δεῖ, εἶπον…) are passed over, so the present lesson shows ἐθέλει and δοκεῖ, not ἐστί.
  - Uninflected words must be written as their lemma, or start with it (ἐάνπερ). This catches tagger slips such as ἄν read as ἐάν, or εἶ as εἰ.
- **Result:** 204 examples for 34 lessons (the alphabet has none). Building takes 10 s. Tapping the marked word opens the Word Inspector at the library's reading. The translation shows only on request (D14).

### 3a. Translation sentences

`grammar/learn/sentences.tsv` holds 88 short sentences of Epos's own, two to five for each lesson from lesson 2 on. Each has its English and every accepted Greek answer.
- **Checks:**
  - Every Greek answer passes Check my Greek with no errors. The check caught one of the developer's own accent slips (στρατιῶταί φασι).
  - No English or Greek line may equal one in the held-out E→G test set (`tests/learn.rs`). Three collisions were found and replaced.
- **The composer as a measure:** Epos's composer reaches an accepted answer for 64 of 88 (`EPOS_SENTENCES_DIFF=1` lists the rest). Its misses are kept as findings for the E→G engine:
  - wrong words: ἠρίστησαν for *took*; ἐπέστελλεν for *was writing a letter*;
  - agreement: σοφὸν γίγνεται;
  - the imperfect where the aorist is wanted: ᾑρεῖτο for *was captured*;
  - lost clauses: *says that…*, *so that…*;
  - no output for some participles and for the optative of wish.
- **A morphology gap:** ᾑρέθη (aorist passive of αἱρέω) is unknown to the analyzer. *Was captured* is answered with ἑάλω until it is added.
- **In drills:** a lesson's drill gives a fifth of its questions to translation, one way and then the other. Lessons with sentences but no form drill (cases, indirect statement, conditions, clauses) drill translation only.
- **Marking (`mark` op):**
  - English → Greek: the same words as a model answer, in any order, are right. Movable nu is ignored, and a grave counts as an acute.
  - The right words with an accent or breathing off count as right, with a note.
  - Otherwise Check my Greek decides: "errors", with its messages; or "different" (no errors, but not the model's words), where the learner can count it right. The nearest model answer is always shown.
  - Greek → English is not marked by the engine. The learner sees the model English and says whether they had it.

### 4. Review

- **Fields:** VocabEntry gains `due`, `interval`, `ease`, `reps` and `lapses`. Their defaults let existing stores migrate without a step.
- **Schedule:** SM-2 in days with four grades.
  - Again: back in ten minutes, and again later in the same session.
  - Good: 1 day, then 3, then the interval × ease.
  - Hard and Easy scale the interval and adjust the ease.
- **Known:** a word whose next review is 21 days or more away counts as known and leaves the queue. Words marked learned by hand stay out.
- **A session:** the words due, oldest first, then up to ten new words, commonest first.

### 5. Progress (D17)

- **Counts:** lessons done of 35, and words new, in practice or known. Nothing else is recorded.
- **LessonProgress:** drills taken, questions answered and right, and done.
- **Done:** a drill with four in five right marks a lesson done, and the learner can also mark it by hand.
- **Next:** Learn's first screen offers the first lesson not done.

## Measurements

| | |
|---|---|
| Lessons | 35 (27 with drills, 34 with examples) |
| Examples | 204 |
| Translation sentences | 88 (64 composed by the engine) |
| Lessons build | 11 s |
| A drill (10 items) | ~0.4 s cold (loads the analyzer), then a few ms |

## Open items

- **Expert review:** the lesson order, drill lemmas and examples are in batch M10-01 (`eval/review/m10-batch-01.md`, written by `tools/learn/review_batch.py`).
- **Example quality:** the examples rest on the library's tagging. A few slips remain (for example δεῖ read as an imperfect). They will be reviewed with the lessons.
- **Accessibility audit, default text size:** unit tests, screenshots and the largest-text audit pass (runs on 0c3c25c and later). At the default size the audit still reports "Dynamic Type font sizes are partially unsupported" for the My words row and the Progress header on Learn, and for the Drill row on a lesson. These were tried without effect:
  - replacing the icon `Label` with an `HStack`;
  - explicit list headers and footers;
  - a value route for My words;
  - one-line details.

  The rows use the same fonts as the rows the audit passes, so this looks like an audit artifact. It needs a look in Xcode's Accessibility Inspector on a simulator before any further CI runs.
