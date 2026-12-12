# Data source licence audit

Audit date: 2026-12-10 (M0). This is a working record, not legal advice.

**Status values**
- **Stated:** the licence is stated on the project's own page or an archival record (Zenodo, figshare, the project website).
- **Confirm:** sources disagree, or only secondary sources were checked. The upstream `LICENSE` file must be read when the source is ingested in M1, before any of its data is committed.

The target licence for derived data is **CC BY-SA 4.0** (see `LICENSE-DATA.md`). CC BY-SA 3.0 material can be adapted under 4.0. Anything **NC** (non-commercial) cannot be mixed into BY-SA data, so it is used for evaluation only and never shipped.

| Source | Used for | Licence | Status | Ship in app data? | Notes |
|---|---|---|---|---|---|
| **LSJ** (PerseusDL/lexica, TEI XML) | Stems, senses, glosses | CC BY-SA 4.0 (confirmed from the repository's licence file) | Yes | Yes | Credit Perseus Digital Library with a link to <https://www.perseus.tufts.edu>; corrections are to be offered back upstream. Used for `grammar/lexicon/lsj/` and `grammar/lexicon/supplement/`. |
| **Morpheus** (PerseusDL/morpheus) stem and ending tables | Bootstrap stems and inflection classes | CC BY-SA 3.0 US, plus "you must offer Perseus any modifications you make" | Stated | Yes (derived tables) | The offer-back condition fits an open project: offer corrections upstream. **libmorpheus** (modern rewrite) is **AGPL-3.0**: do not link it into the app; use it, if at all, only as a build-time reference. Perseids-tools stemlib licence not found; confirm before use. |
| **AGLDT** v2.1 (PerseusDL/treebank_data) | Tagger and parser training, evaluation | CC BY-SA 3.0 (US) | Stated; **confirmed** in the repository README (M1) | Trained parameters and derived rules, yes | Older 1.x releases and some mirrors are **CC BY-NC-SA 2.5**. Use only the current PerseusDL release. M1 evaluation split: `tools/eval/treebank.py`. |
| **Gorman Trees** (vgorman1/Greek-Dependency-Trees; Zenodo 10.5281/zenodo.3596076) | Parser training, evaluation (~550k tokens of prose) | **CC BY-SA 4.0** in the GitHub repository's TREEBANK LICENSE file; the Zenodo snapshot says CC0 1.0 | Checked (M1): the two differ | Yes, treated as **CC BY-SA 4.0** | The repository we use states BY-SA 4.0, so we follow the stricter terms. That is compatible with our data licence and needs attribution. The README's mention of BY-NC-SA was raised in M3; the owner confirmed BY-SA 4.0 (2026-12-10). |
| **PROIEL** (Greek NT, Herodotus) | Evaluation only (Koine and Ionic coverage) | **CC BY-NC-SA 4.0** (UD version: 3.0) | Stated | **No** | NC conflicts with BY-SA data. Keep it in `eval/` tooling and out of shipped data or trained parameters. |
| **Diorisis** corpus (figshare 10.6084/m9.figshare.6187256) | Word frequencies, coverage tests | CC BY 4.0 per Zenodo; CC BY-SA per other references | Confirm | Frequencies only | Partly derived from Perseus (BY-SA 3.0 US), so treat it as **BY-SA** whatever the record says. |
| **Wiktionary** (Ancient Greek entries), via Wiktextract/kaikki.org | **M1 lexicon**: lemmas, principal-part stems, declension data, listed tables for irregulars; accent oracle | CC BY-SA 4.0 (and GFDL) | Stated | Yes (`grammar/lexicon/wikt/`) | Requires attribution to Wiktionary contributors (LICENSE-DATA.md). Wiktextract's extraction adds no terms of its own. See ADR-002. |
| **DCC Greek Core Vocabulary** (dcc.dickinson.edu) | Headline glosses for the top ~500 lemmas | CC BY-SA 3.0 Unported | Stated | Yes | DCC asks users to email them about how the list is used: a courtesy, not a condition. |
| **First1KGreek** (OpenGreekAndLatin) | Additional corpus for coverage | CC BY-SA 4.0 per a mirror | Confirm | Frequencies only | Read the official repository's licence. |
| **Smyth, *Greek Grammar*** (1920) | Rule authoring reference, paradigm fixtures | Public domain (text) | Stated | Yes (citations, paradigms) | Some digitisations carry their own licence. Cite section numbers; don't copy a digitised edition's markup. |
| **Athenaze** (OUP) | Chapter sequence only (plan §8.4) | © Oxford University Press | n/a | **No** | No text, glossary or exercises copied. The chapter mapping lives in `data/private/`. |

## Library texts (M9)

The reader's library (PLAN §5.5, D14) ships the Greek texts below, with Epos's own analyses of them. `tools/library/fetch.sh` fetches them at pinned commits; `library/works.toml` lists the 215 works. Checked 2026-12-12 against each repository's licence file and the `<licence>` element of every file used.

| Source | Pinned commit | Licence | Ship? | Notes |
|---|---|---|---|---|
| **Perseus canonical-greekLit** (PerseusDL) | `8eaad8b` | CC BY-SA 4.0 (repository `license.md`; every file's header) | Yes | Homer, Aeschylus, Sophocles, Euripides, Plato, Xenophon, Aristotle. Perseus asks to be offered any modifications. Its NT (tlg0031, Westcott–Hort) is not used. |
| **First1KGreek** (OpenGreekAndLatin) | `ed91552` | CC BY-SA 4.0 (repository `license.md`; every file's header) | Yes | The Septuagint (Swete) and Aristotle works missing from Perseus. Resolves the "Confirm" row above. |
| **Nestle 1904** (biblicalhumanities) | `713f28a` | Text public domain; XML markup CC BY-SA 4.0 (`xml/README.md`) | Yes | The New Testament. Only `xml/` is used; the morphology in `morph/` is not. |
| LXX-Swete (eliranwong) | – | GPL-3.0 | **No** | Rejected: GPL data is not shipped. First1KGreek's Swete is used instead. |

Attribution for all three goes on the attribution screen and in `NOTICE`.

## Build-time tools

| Tool | Licence | Use |
|---|---|---|
| `fst` crate (BurntSushi) | MIT / Unlicense | Runtime: shipped in the app |
| `unicode-normalization` | MIT / Apache-2.0 | Runtime |
| `serde`, `toml` | MIT / Apache-2.0 | Runtime (lexicon loading) and build |

No GPL or AGPL code is linked into the app (plan §11).

## Action items for M1
1. Read the `LICENSE` file of each source marked **Confirm** at ingestion time and update this table.
2. Add an attribution screen and a `NOTICE` file listing every source above that ships in app data.
3. Record per-morpheme provenance (`sources:` field, plan §7.3), so data from any source can be removed later if a licence problem appears.

## References checked
- Perseus copyright page: https://www.perseus.tufts.edu/hopper/help/copyright.jsp
- PerseusDL lexica: https://github.com/PerseusDL/lexica
- PerseusDL Morpheus: https://github.com/perseusdl/morpheus
- libmorpheus (AGPL): https://pypi.org/project/libmorpheus/
- AGLDT: https://perseusdl.github.io/treebank_data
- Gorman Trees (Zenodo): https://zenodo.org/record/3596076
- PROIEL releases: https://www.github.com/proiel/proiel-treebank/releases
- UD Ancient Greek PROIEL: https://universaldependencies.org/treebanks/grc_proiel
- Diorisis (figshare): https://figshare.com/articles/The_Diorisis_Ancient_Greek_Corpus/6187256
- Diorisis DuckDB record (Zenodo): https://zenodo.org/records/11261146
- DCC Greek Core list: https://dcc.dickinson.edu/el/greek-core-list
