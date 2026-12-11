# Review batches

Batches of generated forms for the expert reviewer (plan §12.3). Each batch
is produced by a script and is safe to regenerate. Fill in the first column
(✓ / ✗ with the correction / ?) and commit, or send the file back; the
corrections become fixtures or lexicon fixes.

| Batch | Script | Contents |
|---|---|---|
| `m1-batch-01.md` | `tools/eval/review_batch.py` | Principal parts of the 40 most frequent rule-generated verbs, key forms of the 40 most frequent nouns, and the most frequent accent disagreements with Wiktionary |
| `m2-batch-01.md` | `tools/eval/meaning_batch.py` | 100 of the 1,000 curated headline glosses, composition on 50 held-out compounds and derivatives (beside LSJ and Wiktionary), and 40 treebank tokens rendered in English |
| `m4-batch-01.md` | `tools/eval/e2g.py --set test --batch` | The 100 held-out English sentences, composed in Greek by the M4 engine, beside the reference Greek and the automatic check |
| `m7-batch-01.md` | `tools/eval/gloss_batch.py . 1001 2939 20` | Every 20th of the 1,939 headline glosses added in M7 (ranks 1001–2939) |
| `m8-batch-01.md` | `tools/reference/review_batch.py` | Reference grammar Part I: letters, sounds, syllables, accent, punctuation (36 topics) |
| `m8-batch-02.md` | `tools/reference/review_batch.py` | Reference grammar Part II: nouns, adjectives, comparison, pronouns, adverbs (42 topics) |
| `m8-batch-03.md` | `tools/reference/review_batch.py` | Reference grammar Part II: numerals and verbs (38 topics) |
| `m8-batch-04.md` | `tools/reference/review_batch.py` | Reference grammar Parts III–IV: word formation; sentence, article, pronouns, cases, prepositions (30 topics) |
| `m8-batch-05.md` | `tools/reference/review_batch.py` | Reference grammar Part IV: voice, moods, tenses, verbal nouns, clauses, discourse, negatives, particles, figures (30 topics) |
