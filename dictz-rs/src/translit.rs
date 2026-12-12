//! Transliteration (0.3.6): a word typed in Latin letters is also looked up
//! in another alphabet ("privet" → "привет"). The tables are the Python
//! edition's `dictz/resources/translit.json` (copied here by
//! `tests/data/parity/make_samples.py`); same results (`translit_golden.json`).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

/// One alphabet's table.
pub struct Table {
    /// Shown in the settings.
    pub name: String,
    map: HashMap<String, String>,
    longest: usize,
    keep_case: bool,
    finals: Vec<(String, String)>,
}

/// Every table by code (`ru`, `el`, `ja-hira`, …).
pub fn tables() -> &'static BTreeMap<String, Table> {
    static T: OnceLock<BTreeMap<String, Table>> = OnceLock::new();
    T.get_or_init(|| {
        let v: serde_json::Value =
            serde_json::from_str(include_str!("translit.json")).unwrap_or_default();
        let mut out = BTreeMap::new();
        if let Some(obj) = v.as_object() {
            for (code, t) in obj {
                let map: HashMap<String, String> = t["map"]
                    .as_object()
                    .map(|m| {
                        m.iter()
                            .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string()))
                            .collect()
                    })
                    .unwrap_or_default();
                let longest = map.keys().map(|k| k.chars().count()).max().unwrap_or(1);
                let finals = t["final"]
                    .as_object()
                    .map(|m| {
                        m.iter()
                            .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string()))
                            .collect()
                    })
                    .unwrap_or_default();
                out.insert(
                    code.clone(),
                    Table {
                        name: t["name"].as_str().unwrap_or(code).to_string(),
                        map,
                        longest,
                        keep_case: t["case"].as_bool().unwrap_or(false),
                        finals,
                    },
                );
            }
        }
        out
    })
}

/// `word` in the alphabet `code` (unchanged when there is no such table).
pub fn transliterate(word: &str, code: &str) -> String {
    let Some(t) = tables().get(code) else {
        return word.to_string();
    };
    let src: Vec<char> = if t.keep_case {
        word.chars().collect()
    } else {
        word.to_lowercase().chars().collect()
    };
    let mut out = String::new();
    let mut i = 0;
    while i < src.len() {
        let mut hit = false;
        for n in (1..=t.longest.min(src.len() - i)).rev() {
            let piece: String = src[i..i + n].iter().collect();
            if let Some(v) = t.map.get(&piece) {
                out.push_str(v);
                i += n;
                hit = true;
                break;
            }
        }
        if !hit {
            out.push(src[i]);
            i += 1;
        }
    }
    for (a, b) in &t.finals {
        out = out
            .split(' ')
            .map(|w| match w.strip_suffix(a.as_str()) {
                Some(stem) => format!("{stem}{b}"),
                None => w.to_string(),
            })
            .collect::<Vec<_>>()
            .join(" ");
    }
    out
}

/// `word` in each enabled alphabet (only for words in Latin letters).
pub fn alternatives(word: &str, codes: &[String]) -> Vec<String> {
    let w = word.trim();
    if w.is_empty() || !w.is_ascii() {
        return Vec::new();
    }
    let low = w.to_lowercase();
    let mut seen = HashSet::new();
    codes
        .iter()
        .filter(|c| tables().contains_key(c.as_str()))
        .map(|c| transliterate(w, c))
        .filter(|x| seen.insert(x.clone()))
        .filter(|x| !x.is_empty() && x != w && *x != low)
        .collect()
}
