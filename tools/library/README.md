# The reader's library

The Read tab's texts (PLAN §5.5, D14): Greek only, with every word's lemma and tag worked out at build time. `library/works.toml` lists the works; licences are in `data/sources/LICENSES.md` ("Library texts").

## Build

Needs the trained models (`grammar/models/`, see `tools/eval/README.md`) and the compiled morphology (`grammar/build/morph.bin`).

1. Fetch the sources at their pinned commits (about 10 s):

   ```bash
   tools/library/fetch.sh
   ```

2. Extract citation units from the TEI and Nestle XML (about 4 s, 3.0M words):

   ```bash
   python3 tools/library/extract.py data/sources/library data/build/library
   ```

3. Tag every word and write the library file:

   ```bash
   cargo run --release --manifest-path core/Cargo.toml -p epos-ffi --example library -- data/build/library grammar/build/library.bin \
     --treebank data/build/treebank/attic.dev.conll,data/build/treebank/other.conll
   ```

   `--treebank` gives each library sentence that the treebanks annotate their lemma and tag (about 4,500 sentences, 72,000 words). Pass only the training and development files: the builder refuses a path naming the test split, so held-out sentences keep the engine's own analysis.

`tools/ios/bundle-assets.sh` copies `grammar/build/library.bin` into the app when it exists.

## Format

One file: an index of works (JSON), then a section per work, then the table of analyses. Opening a work reads only its section. The layout is documented in `core/epos-ffi/src/library.rs`; the engine reads it with the `library` and `read` ops.
