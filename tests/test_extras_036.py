"""0.3.6: morphology, transliteration, export / import, extra sources, Anki,
changeable shortcuts — the golden files the Rust edition checks too."""
from __future__ import annotations

import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent / "data" / "parity"
sys.path.insert(0, str(HERE))

import make_samples as ms  # noqa: E402

from dictz.core import morph, translit  # noqa: E402
from dictz.core import shortcuts as sc  # noqa: E402
from dictz.services import anki, sources  # noqa: E402
from dictz.storage import exchange  # noqa: E402
from dictz.storage.history import HistoryStore  # noqa: E402
from dictz.storage.settings import Preferences  # noqa: E402


def _g(name: str):
    return json.loads((HERE / name).read_text(encoding="utf-8"))


def test_morph_golden() -> None:
    g = _g("morph_golden.json")
    assert g["builtin"] == [[w, morph.builtin_candidates(w)] for w in ms.MORPH_WORDS]
    for name, cases in g["hunspell"].items():
        h = morph.Hunspell(HERE / "hunspell" / f"{name}.aff")
        assert cases == [[w, h.stems(w)] for w, _ in cases]


def test_morph_finds_the_base_form() -> None:
    assert "kalem" in morph.builtin_candidates("kalemler")
    assert "book" in morph.builtin_candidates("books")
    assert "go" in morph.builtin_candidates("went")
    assert "kitap" in morph.builtin_candidates("kitabı")
    assert "gelmek" in morph.builtin_candidates("geliyorum")
    m = morph.Morphology([str(HERE / "hunspell")], builtin=False)
    assert "open" in m.forms("reopened") and "kalem" in m.forms("kalemler")


def test_translit_golden() -> None:
    g = _g("translit_golden.json")
    assert g["cases"] == [[w, c, translit.transliterate(w, c)] for w, c, _ in g["cases"]]
    assert translit.transliterate("privet", "ru") == "привет"
    assert translit.alternatives("привет", ["ru"]) == []


def test_exchange_golden_and_round_trip(tmp_path) -> None:
    g = _g("exchange_golden.json")
    for kind, fmt, text, back in g["exports"]:
        recs = g[kind]
        assert exchange.export(kind, recs, fmt) == text
        assert exchange.parse(text, fmt) == back
        assert [r["word"] for r in back] == [r["word"] for r in recs]
    for fmt, text, back in g["inputs"]:
        assert exchange.parse(text, fmt) == back
    h = HistoryStore(tmp_path / "h.db")
    h.record("apple")
    h.record("apple")
    h.add_favorite("kalem", "pen")
    text = exchange.export("history", h.history_items(), "json")
    h2 = HistoryStore(tmp_path / "h2.db")
    assert h2.import_history(exchange.parse(text, "json")) == 1
    assert h2.history_items()[0]["count"] == 2
    assert h2.import_favorites(exchange.parse(exchange.export("favorites", h.favorite_items(), "csv"), "csv")) == 1
    assert h2.get_note("kalem") == "pen"


def test_sources_golden() -> None:
    g = _g("extra_sources_golden.json")
    assert g["configured"] == [[s.kind, s.name, s.target, s.extra] for s in sources.configured(g["prefs"])]
    w = g["word"]
    assert g["mediawiki_url"][0] == sources.mediawiki_url("https://en.wikipedia.org/w", w)
    assert g["forvo_url"] == sources.forvo_url("K Y", "en", w)
    for text, base, html in g["mediawiki"]:
        assert sources.parse_mediawiki(text, base) == html
    assert sources.parse_lingualibre(g["lingualibre"][0], "eng", "house") == g["lingualibre"][1]
    assert [list(x) for x in sources.parse_dict_response(g["dict"][0])] == g["dict"][1]
    for c, split, args in g["split"]:
        assert sources.split_command(c) == split and sources.program_args(c, "w x") == args


def test_sound_folders(tmp_path) -> None:
    (tmp_path / "en").mkdir()
    (tmp_path / "en" / "House.mp3").write_bytes(b"ID3x")
    sf = sources.SoundFolders([str(tmp_path)])
    body = sf.lookup("house")
    assert 'href="sound://0.mp3"' in body and sf.read("0.mp3") == b"ID3x"
    assert sf.lookup("nothing") == ""


def test_anki_golden() -> None:
    g = _g("anki_golden.json")
    assert anki.note_request(g["prefs"], g["front"], g["back"]) == g["request"]
    assert g["request"]["params"]["note"]["deckName"] == "Default"


def test_shortcuts_golden() -> None:
    g = _g("shortcuts_golden.json")
    assert g["actions"] == [list(a) for a in sc.ACTIONS]
    assert sc.effective(g["lines"]) == g["effective"] and g["effective"]["print"] == ""
    assert "ctrl+k" in sc.conflicts(g["effective"])


def test_ctrl_c_c_setting_moved(tmp_path) -> None:
    f = tmp_path / "settings.json"
    f.write_text(json.dumps({"scan": {"ctrl_c_c": False}}), encoding="utf-8")
    assert Preferences.load(f)["hotkeys.ctrl_c_c"] is False
    f.write_text(json.dumps({"scan": {"ctrl_c_c": False}, "hotkeys": {"ctrl_c_c": True}}), encoding="utf-8")
    assert Preferences.load(f)["hotkeys.ctrl_c_c"] is True
