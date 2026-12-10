# Epos

Ancient Greek ⇄ English translation that runs entirely on the device. It is built on a transparent morpheme-and-rules engine, with a minimal "liquid whitespace" interface.

- **Design & development plan:** [docs/PLAN.md](docs/PLAN.md)
- **Architecture decisions:** [docs/adr/](docs/adr/)
- **Data licence audit:** [data/sources/LICENSES.md](data/sources/LICENSES.md)

## Status

**M0: Foundations** (in progress). A morphology spike in Rust generates and analyses λύω, τιμάω, λόγος, ἄνθρωπος, ποταμός and δῶρον, with accents computed by rule.

```bash
cd core
cargo test
cargo run -q --bin epos-morph -- paradigm τιμάω
cargo run -q --bin epos-morph -- analyze τιμᾷ ανθρωπου ποταμὸν
```

## Layout

| Path | Contents |
|---|---|
| `core/` | Rust workspace: the translation engine (`epos-morph` so far) |
| `grammar/` | Morpheme lexicon and, from M1, morphotactics and rules as data |
| `data/` | Source ingestion and licence records (`data/private/` is git-ignored) |
| `rules/`, `eval/`, `tools/`, `design/`, `apps/ios/` | Reserved for later milestones (see the plan, §10.2) |

## Licences

Code: Apache-2.0 ([LICENSE](LICENSE)). Linguistic data: CC BY-SA 4.0 ([LICENSE-DATA.md](LICENSE-DATA.md)).
