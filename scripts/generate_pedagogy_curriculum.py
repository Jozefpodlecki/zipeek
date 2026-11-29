#!/usr/bin/env python3
"""Regenerate static Rust curriculum tables from canonical JSON assets.

Run: python scripts/generate_pedagogy_curriculum.py
The generated Rust data retains existing compile-time public references and requires
no runtime JSON parser, Cargo dependency, Python build hook, or network access.
"""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "crates/zipeek-pedagogy/assets/curriculum"
OUTPUT = ROOT / "crates/zipeek-pedagogy/src/generated"

def render(value, kind="any"):
    if kind in ("word", "course", "point", "question"):
        typename = {"word": "VocabularyRegion", "course": "GrammarCourse", "point": "GrammarPoint", "question": "GuidedQuestion"}[kind]
        fields = []
        for name, item in value.items():
            subkind = "points" if name == "points" else "array" if kind == "word" and name in ("hanzi", "source_entries", "readings", "hsk_counts") else "any"
            rendered = render(item, subkind)
            if subkind in ("points", "array"):
                rendered = "&" + rendered
            fields.append(f"{name}: {rendered}")
        return typename + " { " + ", ".join(fields) + " }"
    if isinstance(value, str):
        return json.dumps(value, ensure_ascii=False)
    if isinstance(value, int):
        return str(value)
    if isinstance(value, list):
        if kind in ("points", "questions"):
            subkind = "point" if kind == "points" else "question"
            return "[" + ",\n".join("    " + render(item, subkind) for item in value) + ",]"
        if kind == "array":
            return "[" + ", ".join("(" + ", ".join(render(part) for part in item) + ")" if isinstance(item, list) else render(item) for item in value) + "]"
        return "[" + ", ".join(render(item) for item in value) + "]"
    raise ValueError(f"Unexpected curriculum value: {value!r}")

def write(name, contents):
    (OUTPUT / name).write_text(contents, encoding="utf-8")

vocabulary = json.loads((ASSETS / "vocabulary_regions.json").read_text(encoding="utf-8"))
assert len(vocabulary) == 100
write("vocabulary_data.rs", "pub const VOCABULARY_REGIONS: [VocabularyRegion; 100] = [\n" + ",\n".join("    " + render(item, "word") for item in vocabulary) + "\n];\n")
expansion = json.loads((ASSETS / "grammar_expansion.json").read_text(encoding="utf-8"))
assert len(expansion) == 15
write("grammar_expansion_data.rs", "pub static EXPANDED_COURSES: [GrammarCourse; 15] = [\n" + ",\n".join("    " + render(item, "course") for item in expansion) + "\n];\n")
authored = json.loads((ASSETS / "grammar_authored.json").read_text(encoding="utf-8"))
parts = []
for name, course in authored["courses"].items():
    parts.append(f"pub const {name}: GrammarCourse = {render(course, 'course')};")
for name, questions in authored["questions"].items():
    parts.append(f"pub const {name}: [GuidedQuestion; {len(questions)}] = {render(questions, 'questions')};")
write("grammar_authored_data.rs", "\n\n".join(parts) + "\n")
