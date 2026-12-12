"""Transliteration (0.3.6): a word typed in Latin letters is also looked up
in another alphabet — "privet" → "привет", "kalimera" → "καλημερα",
"konnichiha" → "こんにちは", "ktb" → "كتب" (Buckwalter) — like GoldenDict's
transliteration sources.

The tables are ``dictz/resources/translit.json`` (the Rust edition embeds a
copy, written by ``tests/data/parity/make_samples.py``). Longest match
first; letters not in a table stay as they are.
"""
from __future__ import annotations

import json
from functools import lru_cache
from pathlib import Path

TABLES_FILE = Path(__file__).resolve().parent.parent / "resources" / "translit.json"


@lru_cache(maxsize=1)
def tables() -> dict[str, dict]:
    return json.loads(TABLES_FILE.read_text(encoding="utf-8"))


def choices() -> list[tuple[str, str]]:
    """(code, name) of every table, sorted by code."""
    return [(k, v["name"]) for k, v in sorted(tables().items())]


def transliterate(word: str, code: str) -> str:
    t = tables().get(code)
    if t is None:
        return word
    table: dict[str, str] = t["map"]
    keep_case = bool(t.get("case"))
    src = word if keep_case else word.lower()
    longest = max(len(k) for k in table)
    out: list[str] = []
    i = 0
    while i < len(src):
        for n in range(min(longest, len(src) - i), 0, -1):
            piece = src[i:i + n]
            if piece in table:
                out.append(table[piece])
                i += n
                break
        else:
            out.append(src[i])
            i += 1
    text = "".join(out)
    for a, b in t.get("final", {}).items():
        text = " ".join((w[: -len(a)] + b) if w.endswith(a) else w for w in text.split(" "))
    return text


def alternatives(word: str, codes: list[str]) -> list[str]:
    """``word`` in each enabled alphabet (only for words in Latin letters),
    without repeats and without ``word`` itself."""
    w = word.strip()
    if not w or not all(ord(c) < 128 for c in w):
        return []
    out = [transliterate(w, c) for c in codes if c in tables()]
    return [x for x in dict.fromkeys(out) if x and x != w and x != w.lower()]
