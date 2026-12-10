# Evaluation tools

Python 3.11+, standard library only. All paths are relative to the repository root.

1. **Treebank split.** Clone the sources (read-only, not committed), then extract the Attic-prose dev and test split into `data/build/treebank/`:

   ```bash
   git clone https://github.com/PerseusDL/treebank_data ../perseusdl/treebank_data
   git clone https://github.com/vgorman1/Greek-Dependency-Trees ../vgorman1/greek-dependency-trees
   python3 tools/eval/treebank.py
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

`data/build/` and `data/sources/raw/` are git-ignored.
