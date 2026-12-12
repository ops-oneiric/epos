#!/usr/bin/env python3
"""Build the reference grammar (PLAN §5.5) into one JSON file for the app.

Source: grammar/reference/, three levels deep, ordered by name:

    grammar/reference/<NN-part>/_part.md
    grammar/reference/<NN-part>/<NN-chapter>/_chapter.md
    grammar/reference/<NN-part>/<NN-chapter>/<NN-topic>.md

A file starts with `key: value` lines, then a line `---`, then the body.
Keys: title (required), smyth (sections, e.g. "149-156, 159"), rules
(engine rule names this topic explains, comma-separated), status (draft or
reviewed; default draft).

Body blocks, separated by blank lines:
    ### Heading            a subheading
    - item                 a list (one item per line)
    | a | b |              a table; the first row is the header
    : ὅρος | boundary      an example: Greek, then English (cite with a third | part)
    {paradigm λύω | present indicative active}   an engine-generated table
    > text                 an aside
    anything else          a paragraph
Inline *italic* and **bold** are kept as Markdown for the app.

Usage: build.py [--check] [--out grammar/build/reference.json]
--check validates without writing (CI): titles, Smyth sections within
1-3048 and rising, rule names known to grammar/notes/rules.json.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "grammar/reference"
RULES = ROOT / "grammar/notes/rules.json"
SMYTH_LAST = 3048

errors = []


def err(path, msg):
    errors.append(f"{path.relative_to(ROOT)}: {msg}")


def read(path):
    if not path.exists():
        err(path, "missing")
        return {}, ""
    text = path.read_text(encoding="utf-8")
    head, sep, body = text.partition("\n---\n")
    if not sep:
        err(path, "no '---' line after the header")
        head, body = text, ""
    meta = {}
    for line in head.splitlines():
        if not line.strip():
            continue
        k, colon, v = line.partition(":")
        if not colon:
            err(path, f"bad header line {line!r}")
            continue
        meta[k.strip()] = v.strip()
    if not meta.get("title"):
        err(path, "no title")
    return meta, body


def smyth(path, spec):
    """'149-156, 159' -> ['149-156', '159'], checked."""
    out = []
    last = 0
    for part in filter(None, (p.strip() for p in spec.replace("–", "-").split(","))):
        m = re.fullmatch(r"(\d+)(?:-(\d+))?", part)
        if not m:
            err(path, f"bad Smyth section {part!r}")
            continue
        a = int(m.group(1))
        b = int(m.group(2) or a)
        if not (1 <= a <= b <= SMYTH_LAST) or a < last:
            err(path, f"Smyth section {part!r} out of range or order")
        last = b
        out.append(f"{a}–{b}" if b != a else str(a))
    return out


def blocks(path, body):
    out = []
    for chunk in re.split(r"\n\s*\n", body.strip()):
        lines = [l.rstrip() for l in chunk.splitlines() if l.strip()]
        if not lines:
            continue
        first = lines[0]
        if first.startswith("### "):
            out.append({"h": first[4:].strip()})
            if len(lines) > 1:
                out.extend(blocks(path, "\n".join(lines[1:])))
        elif all(l.startswith("- ") for l in lines):
            out.append({"list": [l[2:].strip() for l in lines]})
        elif all(l.startswith("|") for l in lines):
            rows = [[c.strip() for c in l.strip().strip("|").split("|")] for l in lines]
            rows = [r for r in rows if not all(re.fullmatch(r":?-+:?", c) for c in r)]
            if any(len(r) != len(rows[0]) for r in rows):
                err(path, f"table rows differ in length: {first!r}")
            out.append({"table": {"head": rows[0], "rows": rows[1:]}})
        elif all(l.startswith(": ") for l in lines):
            for l in lines:
                parts = [p.strip() for p in l[2:].split("|")]
                ex = {"greek": parts[0], "english": parts[1] if len(parts) > 1 else ""}
                if len(parts) > 2:
                    ex["cite"] = parts[2]
                out.append({"ex": ex})
        elif len(lines) == 1 and re.fullmatch(r"\{paradigm [^}]+\}", first):
            spec = first[len("{paradigm "):-1]
            lemma, _, table = (s.strip() for s in spec.partition("|"))
            out.append({"paradigm": {"lemma": lemma, "table": table or None}})
        elif all(l.startswith(">") for l in lines):
            out.append({"aside": " ".join(l.lstrip("> ").strip() for l in lines)})
        else:
            if any(l.startswith(("- ", "|", ": ", "{")) for l in lines):
                err(path, f"mixed block (add a blank line): {first!r}")
            out.append({"p": " ".join(lines)})
    return out


def slug(path):
    return re.sub(r"^\d+-", "", path.stem if path.is_file() else path.name)


def main():
    check = "--check" in sys.argv
    out_path = ROOT / "grammar/build/reference.json"
    if "--out" in sys.argv:
        out_path = Path(sys.argv[sys.argv.index("--out") + 1])
    known_rules = set(json.loads(RULES.read_text())["rules"])
    parts, ids = [], set()
    for pdir in sorted(d for d in SRC.iterdir() if d.is_dir()):
        pmeta, _ = read(pdir / "_part.md")
        part = {"id": slug(pdir), "title": pmeta.get("title", ""),
                "smyth": smyth(pdir, pmeta.get("smyth", "")), "chapters": []}
        for cdir in sorted(d for d in pdir.iterdir() if d.is_dir()):
            cmeta, cbody = read(cdir / "_chapter.md")
            chapter = {"id": f"{part['id']}.{slug(cdir)}", "title": cmeta.get("title", ""),
                       "smyth": smyth(cdir, cmeta.get("smyth", "")),
                       "intro": cbody.strip(), "topics": []}
            for f in sorted(cdir.glob("[0-9]*.md")):
                meta, body = read(f)
                tid = f"{chapter['id']}.{slug(f)}"
                if tid in ids:
                    err(f, f"duplicate id {tid}")
                ids.add(tid)
                rules = [r.strip() for r in meta.get("rules", "").split(",") if r.strip()]
                for r in rules:
                    if r not in known_rules:
                        err(f, f"unknown rule {r!r}")
                status = meta.get("status", "draft")
                if status not in ("draft", "reviewed"):
                    err(f, f"bad status {status!r}")
                sm = smyth(f, meta.get("smyth", ""))
                if not sm:
                    err(f, "no Smyth sections")
                chapter["topics"].append({
                    "id": tid, "title": meta.get("title", ""), "smyth": sm,
                    "rules": rules, "status": status, "blocks": blocks(f, body),
                })
            part["chapters"].append(chapter)
        parts.append(part)
    # The lessons (grammar/learn/lessons.toml) link topics by id.
    lessons = ROOT / "grammar/learn/lessons.toml"
    if lessons.exists():
        import tomllib
        for lesson in tomllib.loads(lessons.read_text())["lesson"]:
            for t in lesson.get("topics", []):
                if t not in ids:
                    err(lessons, f"lesson {lesson['id']}: no topic {t!r}")
    if errors:
        print("\n".join(errors), file=sys.stderr)
        sys.exit(1)
    n = sum(len(c["topics"]) for p in parts for c in p["chapters"])
    reviewed = sum(t["status"] == "reviewed" for p in parts for c in p["chapters"] for t in c["topics"])
    if not check:
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_text(json.dumps({"parts": parts}, ensure_ascii=False, separators=(",", ":")))
    print(f"reference: {len(parts)} parts, {n} topics ({reviewed} reviewed)"
          + ("" if check else f" -> {out_path.relative_to(ROOT) if out_path.is_relative_to(ROOT) else out_path}"))


if __name__ == "__main__":
    main()
