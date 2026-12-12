"""Morphology (0.3.6): the stem of a word, so "kalemler" finds "kalem" and
"books" finds "book" — like GoldenDict's morphology dictionaries.

Two kinds, both only *propose* forms; the window keeps those a dictionary
really has:

* Built-in rules for English and Turkish (no files needed):
  :func:`builtin_candidates`.
* Hunspell / Myspell dictionaries (``xx_YY.aff`` + ``xx_YY.dic``, the ones of
  LibreOffice, Firefox and ``/usr/share/hunspell``): :class:`Hunspell`, a small
  reader of the affix rules (``PFX`` / ``SFX``, one prefix and one suffix
  stripped, ``FLAG`` long / num / UTF-8).

Same rules as ``dictz-rs/src/morph.rs``; ``tests/data/parity/morph_golden.json``
checks both editions.
"""
from __future__ import annotations

import re
from pathlib import Path

MAX_CANDIDATES = 60

# English forms no rule can reach
EN_IRREGULAR = {
    "went": "go", "gone": "go", "goes": "go", "was": "be", "were": "be", "been": "be", "is": "be", "are": "be",
    "am": "be", "had": "have", "has": "have", "did": "do", "done": "do", "does": "do", "made": "make",
    "said": "say", "saw": "see", "seen": "see", "took": "take", "taken": "take", "came": "come",
    "knew": "know", "known": "know", "got": "get", "gotten": "get", "gave": "give", "given": "give",
    "found": "find", "thought": "think", "told": "tell", "became": "become", "left": "leave", "felt": "feel",
    "brought": "bring", "began": "begin", "begun": "begin", "kept": "keep", "held": "hold", "wrote": "write",
    "written": "write", "stood": "stand", "heard": "hear", "meant": "mean", "met": "meet", "ran": "run",
    "paid": "pay", "sat": "sit", "spoke": "speak", "spoken": "speak", "lay": "lie", "led": "lead",
    "grew": "grow", "grown": "grow", "lost": "lose", "fell": "fall", "fallen": "fall", "sent": "send",
    "built": "build", "understood": "understand", "drew": "draw", "drawn": "draw", "broke": "break",
    "broken": "break", "spent": "spend", "rose": "rise", "risen": "rise", "drove": "drive", "driven": "drive",
    "bought": "buy", "wore": "wear", "worn": "wear", "chose": "choose", "chosen": "choose", "ate": "eat",
    "eaten": "eat", "flew": "fly", "flown": "fly", "sang": "sing", "sung": "sing", "swam": "swim",
    "taught": "teach", "caught": "catch", "fought": "fight", "sold": "sell", "slept": "sleep", "won": "win",
    "forgot": "forget", "forgotten": "forget", "threw": "throw", "thrown": "throw", "hid": "hide",
    "hidden": "hide", "rode": "ride", "ridden": "ride", "shook": "shake", "shaken": "shake", "stole": "steal",
    "stolen": "steal", "woke": "wake", "woken": "wake", "children": "child", "men": "man", "women": "woman",
    "feet": "foot", "teeth": "tooth", "geese": "goose", "mice": "mouse", "people": "person", "oxen": "ox",
    "better": "good", "best": "good", "worse": "bad", "worst": "bad", "data": "datum", "criteria": "criterion",
    "phenomena": "phenomenon", "analyses": "analysis", "crises": "crisis", "theses": "thesis",
}

_VOWELS = "aeiou"


def _en(word: str) -> list[str]:
    w = word
    out: list[str] = []
    if w in EN_IRREGULAR:
        out.append(EN_IRREGULAR[w])
    if w.endswith(("'s", "’s")):
        out.append(w[:-2])
    if w.endswith("s'"):
        out.append(w[:-1])

    def undouble(stem: str) -> None:
        # "running" → "runn" → "run"
        if len(stem) > 2 and stem[-1] == stem[-2] and stem[-1] not in _VOWELS + "ls":
            out.append(stem[:-1])

    if len(w) > 4 and w.endswith("ies"):
        out.append(w[:-3] + "y")
    if len(w) > 4 and w.endswith("ves"):
        out += [w[:-3] + "f", w[:-3] + "fe"]
    if len(w) > 3 and w.endswith("es"):
        out.append(w[:-2])
    if len(w) > 2 and w.endswith("s") and not w.endswith("ss"):
        out.append(w[:-1])
    if len(w) > 4 and w.endswith("ied"):
        out.append(w[:-3] + "y")
    if len(w) > 3 and w.endswith("ed"):
        out += [w[:-2], w[:-1]]
        undouble(w[:-2])
    if len(w) > 4 and w.endswith("ing"):
        out += [w[:-3], w[:-3] + "e"]
        undouble(w[:-3])
        if w.endswith("ying"):
            out.append(w[:-4] + "ie")
    for suf in ("est", "er"):
        if len(w) > len(suf) + 2 and w.endswith(suf):
            stem = w[: -len(suf)]
            out += [stem, stem + "e"]
            if stem.endswith("i"):
                out.append(stem[:-1] + "y")
            undouble(stem)
    if len(w) > 4 and w.endswith("ily"):
        out.append(w[:-3] + "y")
    if len(w) > 4 and w.endswith("ly"):
        out.append(w[:-2])
    for suf in ("ness", "ment", "ful", "less"):
        if len(w) > len(suf) + 2 and w.endswith(suf):
            stem = w[: -len(suf)]
            out.append(stem)
            if stem.endswith("i"):
                out.append(stem[:-1] + "y")
    return out


# Turkish suffixes, stripped up to TR_DEPTH times (plural, case, possessive,
# copula, tense, person). Longest first, so "lerinden" goes before "den".
TR_SUFFIXES = sorted({
    "lar", "ler", "ları", "leri", "larımız", "lerimiz", "larınız", "leriniz",
    "ım", "im", "um", "üm", "m", "ın", "in", "un", "ün", "n", "ı", "i", "u", "ü",
    "sı", "si", "su", "sü", "yı", "yi", "yu", "yü", "ımız", "imiz", "umuz", "ümüz", "ınız", "iniz", "unuz", "ünüz",
    "nın", "nin", "nun", "nün", "a", "e", "ya", "ye", "na", "ne", "da", "de", "ta", "te", "nda", "nde",
    "dan", "den", "tan", "ten", "ndan", "nden", "la", "le", "yla", "yle", "ca", "ce", "ça", "çe",
    "ki", "dır", "dir", "dur", "dür", "tır", "tir", "tur", "tür", "lık", "lik", "luk", "lük",
    "cı", "ci", "cu", "cü", "çı", "çi", "çu", "çü", "sız", "siz", "suz", "süz", "lı", "li", "lu", "lü",
    "yor", "ıyor", "iyor", "uyor", "üyor", "dı", "di", "du", "dü", "tı", "ti", "tu", "tü",
    "mış", "miş", "muş", "müş", "acak", "ecek", "yacak", "yecek", "ar", "er", "ır", "ir", "ur", "ür",
    "sa", "se", "malı", "meli", "mak", "mek", "ma", "me", "yım", "yim", "sın", "sin", "sun", "sün",
    "ız", "iz", "uz", "üz", "yız", "yiz", "nız", "niz", "mız", "miz",
}, key=lambda s: (-len(s), s))
TR_DEPTH = 3
_TR_SOFT = {"b": "p", "c": "ç", "d": "t", "ğ": "k", "g": "k"}
_TR_BACK = "aıou"


def _tr_infinitive(stem: str) -> str:
    """The dictionary form of a verb stem: "gel" → "gelmek", "al" → "almak"."""
    for ch in reversed(stem):
        if ch in _TR_BACK:
            return stem + "mak"
        if ch in "eiöü":
            return stem + "mek"
    return stem + "mek"


def _tr(word: str) -> list[str]:
    out: list[str] = []
    level = [word]
    for _ in range(TR_DEPTH):
        nxt: list[str] = []
        for w in level:
            for suf in TR_SUFFIXES:
                if w.endswith(suf) and len(w) - len(suf) >= 2:
                    stem = w[: -len(suf)]
                    nxt.append(stem)
                    if stem[-1] in _TR_SOFT:  # "kitab" → "kitap", "ağac" → "ağaç"
                        nxt.append(stem[:-1] + _TR_SOFT[stem[-1]])
        nxt = list(dict.fromkeys(nxt))
        out += nxt
        level = nxt
    verbs = [_tr_infinitive(s) for s in out if len(s) >= 2]
    return out + verbs


def builtin_candidates(word: str) -> list[str]:
    """Possible base forms of ``word`` (English rules, then Turkish), lower
    case, without ``word`` itself, at most :data:`MAX_CANDIDATES`."""
    w = word.strip().lower()
    if len(w) < 3 or " " in w:
        return []
    out = list(dict.fromkeys(_en(w) + _tr(w)))
    return [c for c in out if c and c != w][:MAX_CANDIDATES]


# ------------------------------------------------------------------ Hunspell

def _condition(cond: str, suffix: bool) -> re.Pattern | None:
    """Hunspell's condition (``[^aeiou]y``, ``.``) as an anchored regex."""
    if cond in ("", "."):
        return None
    pat = []
    i = 0
    while i < len(cond):
        ch = cond[i]
        if ch == "[":
            j = cond.find("]", i)
            if j < 0:
                return None
            body = cond[i + 1:j]
            neg = body.startswith("^")
            body = body[1:] if neg else body
            pat.append("[" + ("^" if neg else "") + re.escape(body) + "]")
            i = j + 1
            continue
        pat.append("." if ch == "." else re.escape(ch))
        i += 1
    rx = "".join(pat)
    return re.compile((rx + r"\Z") if suffix else ("^" + rx), re.S)


def _split_flags(text: str, mode: str) -> set[str]:
    if mode == "long":
        return {text[i:i + 2] for i in range(0, len(text) - 1, 2)}
    if mode == "num":
        return {f for f in text.split(",") if f}
    return set(text)


class Hunspell:
    """Stems from one ``.aff`` / ``.dic`` pair (read when first used)."""

    def __init__(self, aff: Path | str, dic: Path | str | None = None) -> None:
        self.aff = Path(aff)
        self.dic = Path(dic) if dic else self.aff.with_suffix(".dic")
        self.name = self.aff.stem
        self._words: dict[str, set[str]] | None = None
        self._lower: dict[str, list[str]] = {}
        # (strip, add, condition, flag, cross)
        self._sfx: list[tuple[str, str, re.Pattern | None, str, bool]] = []
        self._pfx: list[tuple[str, str, re.Pattern | None, str, bool]] = []

    @staticmethod
    def _decode(raw: bytes, enc: str) -> str:
        enc = {"microsoft-cp1251": "cp1251", "iso8859-1": "latin-1", "tis620-2533": "tis-620"}.get(enc.lower(), enc)
        try:
            return raw.decode(enc, "replace")
        except LookupError:
            return raw.decode("utf-8", "replace")

    def load(self) -> None:
        if self._words is not None:
            return
        raw = self.aff.read_bytes()
        enc = "utf-8"
        m = re.search(rb"^SET\s+(\S+)", raw, re.M)
        if m:
            enc = m.group(1).decode("ascii", "replace")
        mode = "char"
        cross: dict[tuple[str, str], bool] = {}
        for line in self._decode(raw, enc).splitlines():
            parts = line.split()
            if not parts or parts[0].startswith("#"):
                continue
            if parts[0] == "FLAG" and len(parts) > 1:
                mode = {"long": "long", "num": "num"}.get(parts[1].lower(), "char")
            elif parts[0] in ("SFX", "PFX") and len(parts) >= 4:
                kind, flag = parts[0], parts[1]
                if (kind, flag) not in cross and parts[2] in ("Y", "N") and parts[3].isdigit() and len(parts) == 4:
                    cross[(kind, flag)] = parts[2] == "Y"
                    continue
                if len(parts) < 5 and not (len(parts) == 4 and (kind, flag) in cross):
                    continue
                strip = "" if parts[2] == "0" else parts[2]
                add = parts[3].split("/", 1)[0]
                add = "" if add == "0" else add
                cond = _condition(parts[4] if len(parts) > 4 else ".", kind == "SFX")
                rule = (strip, add, cond, flag, cross.get((kind, flag), False))
                (self._sfx if kind == "SFX" else self._pfx).append(rule)
        words: dict[str, set[str]] = {}
        dic = self._decode(self.dic.read_bytes(), enc).splitlines()
        for line in dic[1:]:
            line = line.strip()
            if not line or line.startswith(("#", "\t")):
                continue
            entry = line.split("\t", 1)[0].split(" ", 1)[0]
            word, _, flags = entry.partition("/")
            if word:
                words.setdefault(word, set()).update(_split_flags(flags, mode))
        self._words = words
        for w in words:
            self._lower.setdefault(w.lower(), []).append(w)

    def _flags(self, word: str) -> list[tuple[str, set[str]]]:
        assert self._words is not None
        return [(w, self._words[w]) for w in self._lower.get(word.lower(), [])]

    def stems(self, word: str) -> list[str]:
        """Base forms of ``word`` in this dictionary (``word`` itself first when
        it is a dictionary word)."""
        self.load()
        out: list[str] = [w for w, _f in self._flags(word)]

        def suffixes(w: str, need_cross: bool) -> list[str]:
            found = []
            for strip, add, cond, flag, cross in self._sfx:
                if need_cross and not cross:
                    continue
                if add and not w.endswith(add):
                    continue
                stem = w[: len(w) - len(add)] + strip
                if not stem or (cond is not None and not cond.search(stem)):
                    continue
                for base, flags in self._flags(stem):
                    if flag in flags:
                        found.append(base)
            return found

        out += suffixes(word, False)
        for strip, add, cond, flag, cross in self._pfx:
            if add and not word.startswith(add):
                continue
            stem = strip + word[len(add):]
            if not stem or (cond is not None and not cond.match(stem)):
                continue
            for base, flags in self._flags(stem):
                if flag in flags:
                    out.append(base)
            if cross:  # "unbelievably": un- and -ably together
                for base in suffixes(stem, True):
                    if flag in self._words.get(base, set()):  # type: ignore[union-attr]
                        out.append(base)
        return list(dict.fromkeys(out))


def hunspell_folders(extra: list[str]) -> list[Path]:
    """The folders searched for ``.aff`` / ``.dic``: the user's, then the
    system's usual places (Linux, LibreOffice)."""
    import sys

    folders = [Path(f).expanduser() for f in extra if str(f).strip()]
    if sys.platform.startswith("linux"):
        folders += [Path("/usr/share/hunspell"), Path("/usr/share/myspell/dicts"), Path("/usr/share/myspell")]
    elif sys.platform == "darwin":
        folders += [Path.home() / "Library" / "Spelling"]
    return list(dict.fromkeys(folders))


def find_hunspell(folders: list[Path]) -> list[Hunspell]:
    """Every ``.aff`` with its ``.dic`` in ``folders`` (not their subfolders),
    one per name (the first folder wins), sorted by name."""
    seen: dict[str, Hunspell] = {}
    for folder in folders:
        try:
            files = sorted(folder.iterdir())
        except OSError:
            continue
        for f in files:
            if f.suffix.lower() == ".aff" and f.with_suffix(".dic").is_file() and f.stem not in seen:
                seen[f.stem] = Hunspell(f)
    return [seen[k] for k in sorted(seen)]


class Morphology:
    """What the window asks: :meth:`forms` = the base forms worth looking up."""

    def __init__(self, folders: list[str] | None = None, builtin: bool = True,
                 disabled: list[str] | None = None) -> None:
        self.builtin = builtin
        off = set(disabled or [])
        self.dictionaries = [h for h in find_hunspell(hunspell_folders(folders or [])) if h.name not in off]

    def forms(self, word: str) -> list[str]:
        w = word.strip()
        if not w:
            return []
        out: list[str] = []
        for h in self.dictionaries:
            try:
                out += h.stems(w)
            except (OSError, ValueError):
                continue
        if self.builtin:
            out += builtin_candidates(w)
        return [f for f in dict.fromkeys(out) if f and f != w]
