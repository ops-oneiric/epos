#!/usr/bin/env python3
"""Quality regression gate (M7).

    python3 tools/eval/regress.py [--update] [--only e2g,coverage,translate]

Recomputes the engine's quality metrics and compares each with
eval/regression/baseline.json. A metric that falls more than its tolerance
below the baseline fails the run (exit 1); a rise is reported so the
baseline can be raised with --update, which only ever ratchets upward.

Suites (each is skipped, with a note, when its inputs are missing):
  e2g        eval/e2g/dev.tsv composed and checked (tools/eval/e2g.py)
  coverage   analyzer against the Attic dev treebank (tools/eval/coverage.py;
             needs data/build/treebank, see tools/eval/README.md)
  translate  golden Greek → English sentences (cargo test -p epos-translate;
             needs trained models in grammar/models)

Held-out sets (treebank test split, eval/e2g/test.tsv) are never used here.
"""
import argparse
import json
import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
BASELINE = os.path.join(ROOT, "eval", "regression", "baseline.json")
PY = sys.executable


def run(cmd, cwd=ROOT):
    p = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    if p.returncode != 0:
        sys.stderr.write(p.stdout + p.stderr)
        raise SystemExit(f"failed: {' '.join(cmd)}")
    return p.stdout


def build():
    run(["cargo", "build", "--release", "-q", "--bin", "epos-morph", "--bin", "epos-compose"],
        cwd=os.path.join(ROOT, "core"))


def suite_e2g():
    out = run([PY, "tools/eval/e2g.py", "--set", "dev"])
    m = {}
    for key, name in [("composed", "composed"), ("auto-grammatical", "grammatical"), ("exact", "exact")]:
        n = re.search(rf"{key}\s+\d+\s+\((\d+)%\)", out)
        m[f"e2g.dev.{name}"] = float(n.group(1))
    m["e2g.dev.chrf"] = float(re.search(r"chrF\s+([\d.]+)", out).group(1))
    return m


def suite_coverage():
    if not os.path.exists(os.path.join(ROOT, "data", "build", "treebank", "attic.dev.tsv")):
        return None
    out = run([PY, "tools/eval/coverage.py", "--split", "dev"])
    m = {}
    for key in ["recognised", "lemma", "lemma+tag"]:
        n = re.search(rf"^\s+{re.escape(key)}\s+([\d.]+)%", out, re.M)
        m[f"coverage.dev.{key}"] = float(n.group(1))
    return m


def suite_translate():
    models = os.environ.get("EPOS_MODELS", os.path.join(ROOT, "grammar", "models"))
    if not all(os.path.exists(os.path.join(models, f)) for f in ("tagger.bin", "parser.bin")):
        return None
    p = subprocess.run(["cargo", "test", "--release", "-q", "-p", "epos-translate", "--test", "golden"],
                       cwd=os.path.join(ROOT, "core"), capture_output=True, text=True)
    if p.returncode != 0:
        sys.stderr.write(p.stdout[-4000:] + p.stderr[-4000:])
    return {"translate.golden.pass": 100.0 if p.returncode == 0 else 0.0}


SUITES = {"e2g": suite_e2g, "coverage": suite_coverage, "translate": suite_translate}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--update", action="store_true", help="raise the baseline to new highs")
    ap.add_argument("--only", default=",".join(SUITES))
    a = ap.parse_args()
    base = json.load(open(BASELINE, encoding="utf-8"))
    build()
    failed, raised = [], False
    for name in a.only.split(","):
        got = SUITES[name]()
        if got is None:
            print(f"{name}: skipped (inputs missing)")
            continue
        for key, value in got.items():
            entry = base["metrics"].get(key)
            if entry is None:
                print(f"  {key:28s} {value:6.1f}  (new metric)")
                if a.update:
                    base["metrics"][key] = {"value": value, "tolerance": base["default_tolerance"]}
                    raised = True
                continue
            floor = entry["value"] - entry["tolerance"]
            mark = "ok"
            if value < floor:
                mark = "REGRESSED"
                failed.append(f"{key}: {value} < {entry['value']} - {entry['tolerance']}")
            elif value > entry["value"]:
                mark = "improved"
                if a.update:
                    entry["value"] = value
                    raised = True
            print(f"  {key:28s} {value:6.1f}  baseline {entry['value']:6.1f}  {mark}")
    if raised:
        with open(BASELINE, "w", encoding="utf-8") as f:
            json.dump(base, f, indent=2, ensure_ascii=False)
            f.write("\n")
        print(f"baseline raised: {os.path.relpath(BASELINE, ROOT)}")
    if failed:
        print("\nregressions:\n  " + "\n  ".join(failed))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
