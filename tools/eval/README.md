# Evaluation tools

Python 3.11+, standard library only. All paths are relative to the repository root.

1. **Treebank split.** Clone the sources (read-only, not committed), then extract the Attic-prose dev and test split into `data/build/treebank/`:

   ```bash
   git clone https://github.com/PerseusDL/treebank_data ../perseusdl/treebank_data
   git clone https://github.com/vgorman1/Greek-Dependency-Trees ../vgorman1/greek-dependency-trees
   mkdir -p data/build/treebank
   python3 -I tools/eval/treebank.py ../perseusdl/treebank_data/v2.1/Greek/texts \
     "../vgorman1/greek-dependency-trees/xml versions" data/build/treebank
   ```

2. **Lexicon and accent oracle.** Download the Ancient Greek Wiktextract dump from kaikki.org to `data/sources/raw/kaikki/grc.jsonl`, then build the lexicon and the accent oracle `data/build/oracle/forms.tsv`:

   ```bash
   python3 tools/ingest/kaikki.py data/sources/raw/kaikki/grc.jsonl .
   ```

3. **Coverage and accent scores** (builds the release CLI first):

   ```bash
   python3 tools/eval/coverage.py --oracle [--split test] [--misses 30]
   ```

4. **Review batch** for the expert reviewer:

   ```bash
   python3 tools/eval/review_batch.py eval/review/m1-batch-02.md
   ```

5. **Tagger and parser models** (M3). `treebank.py` also writes whole trees: `attic.{dev,test}.conll`, plus `other.conll` with non-Attic prose (Herodotus, Polybius, Plutarch, …) for training only. Sentences sharing six words in a row with the test split are dropped from `other.conll`. Train on dev + other, then score on the held-out test split:

   ```bash
   cd core
   cargo build --release
   ./target/release/epos-syntax train ../data/build/treebank/attic.dev.conll,../data/build/treebank/other.conll 6 8
   ./target/release/epos-syntax eval ../data/build/treebank/attic.test.conll
   ```

   The models go to `grammar/models/` (or `$EPOS_MODELS`). They are git-ignored build outputs (about 63 MB). `EPOS_BY_REL=1` adds per-relation errors to `eval`.

6. **Parallel set and chrF** (M3). Sparse-clone the Perseus Greek texts and their English translations, then extract 500 aligned sections of Xenophon and Lysias. Sections that overlap the treebanks are excluded. Translate them and score with chrF:

   ```bash
   git clone --filter=blob:none --sparse https://github.com/PerseusDL/canonical-greekLit ../perseusdl/canonical-greekLit
   (cd ../perseusdl/canonical-greekLit && git sparse-checkout set data/tlg0032/tlg006 data/tlg0032/tlg002 data/tlg0059/tlg002 data/tlg0540)
   python3 -I tools/eval/parallel.py ../perseusdl/canonical-greekLit/data .
   core/target/release/epos translate --tsv < data/build/parallel/attic.tsv > data/build/parallel/hyp.tsv
   python3 tools/eval/chrf.py data/build/parallel/attic.tsv data/build/parallel/hyp.tsv
   ```

   The English references are evaluation-only and are never shipped.

7. **English → Greek** (M4). Lemma frequencies for lexeme choice come from the treebank training splits (dev + other; never test). Then compose and check the sentence sets:

   ```bash
   python3 -I tools/ingest/lemma_freq.py data/build/treebank grammar/e2g
   (cd core && cargo build --release)
   python3 tools/eval/e2g.py --set dev
   python3 tools/eval/e2g.py --set test --batch eval/review/m4-batch-02.md
   ```

   `eval/e2g/test.tsv` is held out. Run it to measure, never to develop the engine.

8. **Quality regression gate** (M7). Recomputes the English → Greek dev scores, the analyzer coverage on the dev treebank and (with trained models) the golden translations, and fails if any metric drops below `eval/regression/baseline.json` by more than its tolerance. CI runs it on every push; the weekly run also trains the models. After a real improvement, raise the floors:

   ```bash
   python3 tools/eval/regress.py --update
   ```

`data/build/`, `data/sources/raw/` and `grammar/models/` are git-ignored.
