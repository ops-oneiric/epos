# Data licence

The linguistic data in this repository and anything derived from it are
licensed under **Creative Commons Attribution-ShareAlike 4.0 International
(CC BY-SA 4.0)**: <https://creativecommons.org/licenses/by-sa/4.0/>.
This covers grammar files, lexicon files, glosses, rules, test fixtures and
compiled artifacts such as FST files and lexicon databases.

Several upstream sources are CC BY-SA 3.0. That licence allows adaptations
to be released under a later version with the same licence elements. Each
source and its licence is listed in [`data/sources/LICENSES.md`](data/sources/LICENSES.md).

## Attribution

- `grammar/lexicon/wikt/` is derived from **Wiktionary**'s Ancient Greek
  entries (© Wiktionary contributors, CC BY-SA 4.0,
  <https://en.wiktionary.org>), extracted with Wiktextract (kaikki.org).
- `grammar/lexicon/lsj/` and `grammar/lexicon/supplement/` are derived from
  the Liddell–Scott–Jones *Greek–English Lexicon* as digitised by the
  **Perseus Digital Library** (Tufts University, CC BY-SA 4.0,
  <https://www.perseus.tufts.edu>; source: PerseusDL/lexica).

Source code (Rust, Swift, Python, build scripts) is licensed under the
Apache License 2.0; see [`LICENSE`](LICENSE).

The Greek typeface, `apps/ios/Epos/Fonts/GentiumPlus-Regular.ttf`
(Gentium Plus 6.200, © SIL Global), is bundled unmodified under the **SIL
Open Font License 1.1**, included as `apps/ios/Epos/Fonts/GentiumPlus-OFL.txt`.
"Gentium" and "SIL" are Reserved Font Names: the font must not be modified
(subset included) under that name.

Files under `data/private/` are not covered by either licence. They are
git-ignored and never distributed.
