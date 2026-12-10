# Review batches

Batches of generated forms for the expert reviewer (plan §12.3). Each batch
is produced by a script and is safe to regenerate. Fill in the first column
(✓ / ✗ with the correction / ?) and commit, or send the file back; the
corrections become fixtures or lexicon fixes.

| Batch | Script | Contents |
|---|---|---|
| `m1-batch-01.md` | `tools/eval/review_batch.py` | Principal parts of the 40 most frequent rule-generated verbs, key forms of the 40 most frequent nouns, and the most frequent accent disagreements with Wiktionary |
| `m2-batch-01.md` | `tools/eval/meaning_batch.py` | 100 of the 1,000 curated headline glosses, composition on 50 held-out compounds and derivatives (beside LSJ and Wiktionary), and 40 treebank tokens rendered in English |
