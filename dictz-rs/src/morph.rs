//! Morphology (0.3.6): the stem of a word, so "kalemler" finds "kalem" and
//! "books" finds "book" — the same rules as the Python edition's
//! `dictz/core/morph.py` (checked by `tests/data/parity/morph_golden.json`).
//!
//! * [`builtin_candidates`]: English and Turkish rules, no files needed.
//! * [`Hunspell`]: the affix rules of a Hunspell / Myspell `.aff` + `.dic`
//!   pair (one prefix and one suffix stripped).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// At most this many built-in candidates.
pub const MAX_CANDIDATES: usize = 60;

const EN_IRREGULAR: &[(&str, &str)] = &[
    ("went", "go"),
    ("gone", "go"),
    ("goes", "go"),
    ("was", "be"),
    ("were", "be"),
    ("been", "be"),
    ("is", "be"),
    ("are", "be"),
    ("am", "be"),
    ("had", "have"),
    ("has", "have"),
    ("did", "do"),
    ("done", "do"),
    ("does", "do"),
    ("made", "make"),
    ("said", "say"),
    ("saw", "see"),
    ("seen", "see"),
    ("took", "take"),
    ("taken", "take"),
    ("came", "come"),
    ("knew", "know"),
    ("known", "know"),
    ("got", "get"),
    ("gotten", "get"),
    ("gave", "give"),
    ("given", "give"),
    ("found", "find"),
    ("thought", "think"),
    ("told", "tell"),
    ("became", "become"),
    ("left", "leave"),
    ("felt", "feel"),
    ("brought", "bring"),
    ("began", "begin"),
    ("begun", "begin"),
    ("kept", "keep"),
    ("held", "hold"),
    ("wrote", "write"),
    ("written", "write"),
    ("stood", "stand"),
    ("heard", "hear"),
    ("meant", "mean"),
    ("met", "meet"),
    ("ran", "run"),
    ("paid", "pay"),
    ("sat", "sit"),
    ("spoke", "speak"),
    ("spoken", "speak"),
    ("lay", "lie"),
    ("led", "lead"),
    ("grew", "grow"),
    ("grown", "grow"),
    ("lost", "lose"),
    ("fell", "fall"),
    ("fallen", "fall"),
    ("sent", "send"),
    ("built", "build"),
    ("understood", "understand"),
    ("drew", "draw"),
    ("drawn", "draw"),
    ("broke", "break"),
    ("broken", "break"),
    ("spent", "spend"),
    ("rose", "rise"),
    ("risen", "rise"),
    ("drove", "drive"),
    ("driven", "drive"),
    ("bought", "buy"),
    ("wore", "wear"),
    ("worn", "wear"),
    ("chose", "choose"),
    ("chosen", "choose"),
    ("ate", "eat"),
    ("eaten", "eat"),
    ("flew", "fly"),
    ("flown", "fly"),
    ("sang", "sing"),
    ("sung", "sing"),
    ("swam", "swim"),
    ("taught", "teach"),
    ("caught", "catch"),
    ("fought", "fight"),
    ("sold", "sell"),
    ("slept", "sleep"),
    ("won", "win"),
    ("forgot", "forget"),
    ("forgotten", "forget"),
    ("threw", "throw"),
    ("thrown", "throw"),
    ("hid", "hide"),
    ("hidden", "hide"),
    ("rode", "ride"),
    ("ridden", "ride"),
    ("shook", "shake"),
    ("shaken", "shake"),
    ("stole", "steal"),
    ("stolen", "steal"),
    ("woke", "wake"),
    ("woken", "wake"),
    ("children", "child"),
    ("men", "man"),
    ("women", "woman"),
    ("feet", "foot"),
    ("teeth", "tooth"),
    ("geese", "goose"),
    ("mice", "mouse"),
    ("people", "person"),
    ("oxen", "ox"),
    ("better", "good"),
    ("best", "good"),
    ("worse", "bad"),
    ("worst", "bad"),
    ("data", "datum"),
    ("criteria", "criterion"),
    ("phenomena", "phenomenon"),
    ("analyses", "analysis"),
    ("crises", "crisis"),
    ("theses", "thesis"),
];

const VOWELS: &str = "aeiou";

fn n(s: &str) -> usize {
    s.chars().count()
}

/// `s` without its last `k` letters.
fn cut(s: &str, k: usize) -> String {
    let c: Vec<char> = s.chars().collect();
    c[..c.len().saturating_sub(k)].iter().collect()
}

fn last(s: &str, back: usize) -> Option<char> {
    s.chars().rev().nth(back)
}

fn uniq(v: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    v.into_iter().filter(|x| seen.insert(x.clone())).collect()
}

fn en(w: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some((_, b)) = EN_IRREGULAR.iter().find(|(a, _)| *a == w) {
        out.push(b.to_string());
    }
    if w.ends_with("'s") || w.ends_with("’s") {
        out.push(cut(w, 2));
    }
    if w.ends_with("s'") {
        out.push(cut(w, 1));
    }
    let undouble = |stem: &str, out: &mut Vec<String>| {
        if n(stem) > 2 {
            let (a, b) = (last(stem, 0), last(stem, 1));
            if a == b
                && !a
                    .map(|c| VOWELS.contains(c) || c == 'l' || c == 's')
                    .unwrap_or(true)
            {
                out.push(cut(stem, 1));
            }
        }
    };
    let len = n(w);
    if len > 4 && w.ends_with("ies") {
        out.push(cut(w, 3) + "y");
    }
    if len > 4 && w.ends_with("ves") {
        out.push(cut(w, 3) + "f");
        out.push(cut(w, 3) + "fe");
    }
    if len > 3 && w.ends_with("es") {
        out.push(cut(w, 2));
    }
    if len > 2 && w.ends_with('s') && !w.ends_with("ss") {
        out.push(cut(w, 1));
    }
    if len > 4 && w.ends_with("ied") {
        out.push(cut(w, 3) + "y");
    }
    if len > 3 && w.ends_with("ed") {
        out.push(cut(w, 2));
        out.push(cut(w, 1));
        undouble(&cut(w, 2), &mut out);
    }
    if len > 4 && w.ends_with("ing") {
        out.push(cut(w, 3));
        out.push(cut(w, 3) + "e");
        undouble(&cut(w, 3), &mut out);
        if w.ends_with("ying") {
            out.push(cut(w, 4) + "ie");
        }
    }
    for suf in ["est", "er"] {
        if len > suf.len() + 2 && w.ends_with(suf) {
            let stem = cut(w, suf.len());
            out.push(stem.clone());
            out.push(format!("{stem}e"));
            if stem.ends_with('i') {
                out.push(cut(&stem, 1) + "y");
            }
            undouble(&stem, &mut out);
        }
    }
    if len > 4 && w.ends_with("ily") {
        out.push(cut(w, 3) + "y");
    }
    if len > 4 && w.ends_with("ly") {
        out.push(cut(w, 2));
    }
    for suf in ["ness", "ment", "ful", "less"] {
        if len > suf.len() + 2 && w.ends_with(suf) {
            let stem = cut(w, suf.len());
            out.push(stem.clone());
            if stem.ends_with('i') {
                out.push(cut(&stem, 1) + "y");
            }
        }
    }
    out
}

const TR_RAW: &[&str] = &[
    "lar",
    "ler",
    "ları",
    "leri",
    "larımız",
    "lerimiz",
    "larınız",
    "leriniz",
    "ım",
    "im",
    "um",
    "üm",
    "m",
    "ın",
    "in",
    "un",
    "ün",
    "n",
    "ı",
    "i",
    "u",
    "ü",
    "sı",
    "si",
    "su",
    "sü",
    "yı",
    "yi",
    "yu",
    "yü",
    "ımız",
    "imiz",
    "umuz",
    "ümüz",
    "ınız",
    "iniz",
    "unuz",
    "ünüz",
    "nın",
    "nin",
    "nun",
    "nün",
    "a",
    "e",
    "ya",
    "ye",
    "na",
    "ne",
    "da",
    "de",
    "ta",
    "te",
    "nda",
    "nde",
    "dan",
    "den",
    "tan",
    "ten",
    "ndan",
    "nden",
    "la",
    "le",
    "yla",
    "yle",
    "ca",
    "ce",
    "ça",
    "çe",
    "ki",
    "dır",
    "dir",
    "dur",
    "dür",
    "tır",
    "tir",
    "tur",
    "tür",
    "lık",
    "lik",
    "luk",
    "lük",
    "cı",
    "ci",
    "cu",
    "cü",
    "çı",
    "çi",
    "çu",
    "çü",
    "sız",
    "siz",
    "suz",
    "süz",
    "lı",
    "li",
    "lu",
    "lü",
    "yor",
    "ıyor",
    "iyor",
    "uyor",
    "üyor",
    "dı",
    "di",
    "du",
    "dü",
    "tı",
    "ti",
    "tu",
    "tü",
    "mış",
    "miş",
    "muş",
    "müş",
    "acak",
    "ecek",
    "yacak",
    "yecek",
    "ar",
    "er",
    "ır",
    "ir",
    "ur",
    "ür",
    "sa",
    "se",
    "malı",
    "meli",
    "mak",
    "mek",
    "ma",
    "me",
    "yım",
    "yim",
    "sın",
    "sin",
    "sun",
    "sün",
    "ız",
    "iz",
    "uz",
    "üz",
    "yız",
    "yiz",
    "nız",
    "niz",
    "mız",
    "miz",
];
const TR_DEPTH: usize = 3;

/// Turkish suffixes, longest first (then alphabetical) — like `TR_SUFFIXES`.
pub fn tr_suffixes() -> &'static [String] {
    static S: OnceLock<Vec<String>> = OnceLock::new();
    S.get_or_init(|| {
        let mut v: Vec<String> = uniq(TR_RAW.iter().map(|s| s.to_string()).collect());
        v.sort_by(|a, b| n(b).cmp(&n(a)).then(a.cmp(b)));
        v
    })
}

fn tr_soft(c: char) -> Option<char> {
    match c {
        'b' => Some('p'),
        'c' => Some('ç'),
        'd' => Some('t'),
        'ğ' | 'g' => Some('k'),
        _ => None,
    }
}

fn tr_infinitive(stem: &str) -> String {
    for ch in stem.chars().rev() {
        if "aıou".contains(ch) {
            return format!("{stem}mak");
        }
        if "eiöü".contains(ch) {
            return format!("{stem}mek");
        }
    }
    format!("{stem}mek")
}

fn tr(word: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut level = vec![word.to_string()];
    for _ in 0..TR_DEPTH {
        let mut nxt: Vec<String> = Vec::new();
        for w in &level {
            for suf in tr_suffixes() {
                if w.ends_with(suf.as_str()) && n(w) >= n(suf) + 2 {
                    let stem = w[..w.len() - suf.len()].to_string();
                    let lc = last(&stem, 0);
                    nxt.push(stem.clone());
                    if let Some(s) = lc.and_then(tr_soft) {
                        nxt.push(format!("{}{}", cut(&stem, 1), s));
                    }
                }
            }
        }
        let nxt = uniq(nxt);
        out.extend(nxt.iter().cloned());
        level = nxt;
    }
    let verbs: Vec<String> = out
        .iter()
        .filter(|s| n(s) >= 2)
        .map(|s| tr_infinitive(s))
        .collect();
    out.extend(verbs);
    out
}

/// Possible base forms of `word` (English rules, then Turkish), lower case,
/// without `word` itself, at most [`MAX_CANDIDATES`].
pub fn builtin_candidates(word: &str) -> Vec<String> {
    let w = word.trim().to_lowercase();
    if n(&w) < 3 || w.contains(' ') {
        return Vec::new();
    }
    let mut all = en(&w);
    all.extend(tr(&w));
    uniq(all)
        .into_iter()
        .filter(|c| !c.is_empty() && *c != w)
        .take(MAX_CANDIDATES)
        .collect()
}

// ------------------------------------------------------------------ Hunspell

#[derive(Debug, Clone)]
enum Elem {
    Any,
    Lit(char),
    Class(bool, Vec<char>),
}

impl Elem {
    fn hit(&self, c: char) -> bool {
        match self {
            Elem::Any => true,
            Elem::Lit(x) => *x == c,
            Elem::Class(neg, set) => set.contains(&c) != *neg,
        }
    }
}

/// Hunspell's condition (`[^aeiou]y`, `.`); `None` = any word.
fn condition(cond: &str) -> Option<Vec<Elem>> {
    if cond.is_empty() || cond == "." {
        return None;
    }
    let chars: Vec<char> = cond.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '[' {
            let j = chars[i..].iter().position(|&x| x == ']')? + i;
            let mut body: Vec<char> = chars[i + 1..j].to_vec();
            let neg = body.first() == Some(&'^');
            if neg {
                body.remove(0);
            }
            out.push(Elem::Class(neg, body));
            i = j + 1;
            continue;
        }
        out.push(if c == '.' { Elem::Any } else { Elem::Lit(c) });
        i += 1;
    }
    Some(out)
}

fn cond_end(cond: &Option<Vec<Elem>>, s: &str) -> bool {
    let Some(c) = cond else { return true };
    let chars: Vec<char> = s.chars().collect();
    if chars.len() < c.len() {
        return false;
    }
    let tail = &chars[chars.len() - c.len()..];
    c.iter().zip(tail).all(|(e, ch)| e.hit(*ch))
}

fn cond_start(cond: &Option<Vec<Elem>>, s: &str) -> bool {
    let Some(c) = cond else { return true };
    let chars: Vec<char> = s.chars().collect();
    chars.len() >= c.len() && c.iter().zip(&chars).all(|(e, ch)| e.hit(*ch))
}

#[derive(Clone)]
struct Rule {
    strip: String,
    add: String,
    cond: Option<Vec<Elem>>,
    flag: String,
    cross: bool,
}

fn split_flags(text: &str, mode: &str) -> HashSet<String> {
    match mode {
        "long" => {
            let c: Vec<char> = text.chars().collect();
            c.chunks(2)
                .filter(|p| p.len() == 2)
                .map(|p| p.iter().collect())
                .collect()
        }
        "num" => text
            .split(',')
            .filter(|f| !f.is_empty())
            .map(String::from)
            .collect(),
        _ => text.chars().map(String::from).collect(),
    }
}

fn decode(raw: &[u8], enc: &str) -> String {
    let label = match enc.to_lowercase().as_str() {
        "microsoft-cp1251" => "windows-1251".to_string(),
        "iso8859-1" => "iso-8859-1".to_string(),
        "tis620-2533" => "windows-874".to_string(),
        e => e.to_string(),
    };
    match encoding_rs::Encoding::for_label(label.as_bytes()) {
        Some(e) => e.decode_without_bom_handling(raw).0.into_owned(),
        None => String::from_utf8_lossy(raw).into_owned(),
    }
}

struct Loaded {
    words: HashMap<String, HashSet<String>>,
    lower: HashMap<String, Vec<String>>,
    sfx: Vec<Rule>,
    pfx: Vec<Rule>,
}

/// Stems from one `.aff` / `.dic` pair (read when first used).
pub struct Hunspell {
    /// The `.aff` file.
    pub aff: PathBuf,
    /// The `.dic` file.
    pub dic: PathBuf,
    /// `en_US`, the file name without `.aff`.
    pub name: String,
    loaded: OnceLock<Option<Loaded>>,
}

impl Hunspell {
    /// The pair `aff` + the `.dic` beside it.
    pub fn new(aff: &Path) -> Self {
        Self {
            aff: aff.to_path_buf(),
            dic: aff.with_extension("dic"),
            name: aff
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
            loaded: OnceLock::new(),
        }
    }

    fn load(&self) -> Option<&Loaded> {
        self.loaded
            .get_or_init(|| {
                let raw = std::fs::read(&self.aff).ok()?;
                let mut enc = "utf-8".to_string();
                for line in raw.split(|&b| b == b'\n') {
                    let l = String::from_utf8_lossy(line);
                    let p: Vec<&str> = l.split_whitespace().collect();
                    if p.len() >= 2 && p[0] == "SET" {
                        enc = p[1].to_string();
                        break;
                    }
                }
                let mut mode = "char";
                let mut cross: HashMap<(String, String), bool> = HashMap::new();
                let (mut sfx, mut pfx) = (Vec::new(), Vec::new());
                for line in decode(&raw, &enc).lines() {
                    let p: Vec<&str> = line.split_whitespace().collect();
                    if p.is_empty() || p[0].starts_with('#') {
                        continue;
                    }
                    if p[0] == "FLAG" && p.len() > 1 {
                        mode = match p[1].to_lowercase().as_str() {
                            "long" => "long",
                            "num" => "num",
                            _ => "char",
                        };
                    } else if (p[0] == "SFX" || p[0] == "PFX") && p.len() >= 4 {
                        let key = (p[0].to_string(), p[1].to_string());
                        if !cross.contains_key(&key)
                            && (p[2] == "Y" || p[2] == "N")
                            && !p[3].is_empty()
                            && p[3].chars().all(|c| c.is_ascii_digit())
                            && p.len() == 4
                        {
                            cross.insert(key, p[2] == "Y");
                            continue;
                        }
                        if p.len() < 5 && !(p.len() == 4 && cross.contains_key(&key)) {
                            continue;
                        }
                        let strip = if p[2] == "0" { "" } else { p[2] };
                        let add = p[3].split('/').next().unwrap_or("");
                        let add = if add == "0" { "" } else { add };
                        let rule = Rule {
                            strip: strip.to_string(),
                            add: add.to_string(),
                            cond: condition(if p.len() > 4 { p[4] } else { "." }),
                            flag: p[1].to_string(),
                            cross: cross.get(&key).copied().unwrap_or(false),
                        };
                        if p[0] == "SFX" {
                            sfx.push(rule);
                        } else {
                            pfx.push(rule);
                        }
                    }
                }
                let dic = decode(&std::fs::read(&self.dic).ok()?, &enc);
                let mut words: HashMap<String, HashSet<String>> = HashMap::new();
                let mut order: Vec<String> = Vec::new();
                for line in dic.lines().skip(1) {
                    let line = line.trim();
                    if line.is_empty() || line.starts_with('#') || line.starts_with('\t') {
                        continue;
                    }
                    let entry = line.split('\t').next().unwrap_or("");
                    let entry = entry.split(' ').next().unwrap_or("");
                    let (word, flags) = entry.split_once('/').unwrap_or((entry, ""));
                    if !word.is_empty() {
                        if !words.contains_key(word) {
                            order.push(word.to_string());
                        }
                        words
                            .entry(word.to_string())
                            .or_default()
                            .extend(split_flags(flags, mode));
                    }
                }
                let mut lower: HashMap<String, Vec<String>> = HashMap::new();
                for w in order {
                    lower.entry(w.to_lowercase()).or_default().push(w);
                }
                Some(Loaded {
                    words,
                    lower,
                    sfx,
                    pfx,
                })
            })
            .as_ref()
    }

    /// Base forms of `word` in this dictionary (`word` itself first when it
    /// is a dictionary word).
    pub fn stems(&self, word: &str) -> Vec<String> {
        let Some(l) = self.load() else {
            return Vec::new();
        };
        let flags = |w: &str| -> Vec<(&String, &HashSet<String>)> {
            l.lower
                .get(&w.to_lowercase())
                .map(|v| v.iter().map(|x| (x, &l.words[x])).collect())
                .unwrap_or_default()
        };
        let suffixes = |w: &str, need_cross: bool| -> Vec<String> {
            let mut found = Vec::new();
            for r in &l.sfx {
                if need_cross && !r.cross {
                    continue;
                }
                if !r.add.is_empty() && !w.ends_with(r.add.as_str()) {
                    continue;
                }
                let stem = format!("{}{}", &w[..w.len() - r.add.len()], r.strip);
                if stem.is_empty() || !cond_end(&r.cond, &stem) {
                    continue;
                }
                for (base, fl) in flags(&stem) {
                    if fl.contains(&r.flag) {
                        found.push(base.clone());
                    }
                }
            }
            found
        };
        let mut out: Vec<String> = flags(word).into_iter().map(|(w, _)| w.clone()).collect();
        out.extend(suffixes(word, false));
        for r in &l.pfx {
            if !r.add.is_empty() && !word.starts_with(r.add.as_str()) {
                continue;
            }
            let stem = format!("{}{}", r.strip, &word[r.add.len()..]);
            if stem.is_empty() || !cond_start(&r.cond, &stem) {
                continue;
            }
            for (base, fl) in flags(&stem) {
                if fl.contains(&r.flag) {
                    out.push(base.clone());
                }
            }
            if r.cross {
                for base in suffixes(&stem, true) {
                    if l.words.get(&base).is_some_and(|f| f.contains(&r.flag)) {
                        out.push(base);
                    }
                }
            }
        }
        uniq(out)
    }
}

/// The folders searched for `.aff` / `.dic`: the user's, then the system's.
pub fn hunspell_folders(extra: &[String]) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = extra
        .iter()
        .filter(|f| !f.trim().is_empty())
        .map(|f| crate::paths::expand_user(f))
        .collect();
    if cfg!(target_os = "linux") {
        v.push("/usr/share/hunspell".into());
        v.push("/usr/share/myspell/dicts".into());
        v.push("/usr/share/myspell".into());
    } else if cfg!(target_os = "macos") {
        if let Some(h) = std::env::var_os("HOME") {
            v.push(PathBuf::from(h).join("Library").join("Spelling"));
        }
    }
    let mut seen = HashSet::new();
    v.retain(|p| seen.insert(p.clone()));
    v
}

/// Every `.aff` with its `.dic` in `folders`, one per name, sorted by name.
pub fn find_hunspell(folders: &[PathBuf]) -> Vec<Hunspell> {
    let mut seen: HashMap<String, Hunspell> = HashMap::new();
    for folder in folders {
        let Ok(rd) = std::fs::read_dir(folder) else {
            continue;
        };
        let mut files: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        files.sort();
        for f in files {
            let is_aff = f
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase() == "aff")
                .unwrap_or(false);
            if is_aff && f.with_extension("dic").is_file() {
                let h = Hunspell::new(&f);
                seen.entry(h.name.clone()).or_insert(h);
            }
        }
    }
    let mut v: Vec<Hunspell> = seen.into_values().collect();
    v.sort_by(|a, b| a.name.cmp(&b.name));
    v
}

/// What the window asks: [`Morphology::forms`] = the base forms to look up.
pub struct Morphology {
    builtin: bool,
    /// The Hunspell dictionaries in use.
    pub dictionaries: Vec<Hunspell>,
}

impl Morphology {
    /// From the settings `morphology.folders`, `.builtin`, `.disabled`.
    pub fn new(folders: &[String], builtin: bool, disabled: &[String]) -> Self {
        let dictionaries = find_hunspell(&hunspell_folders(folders))
            .into_iter()
            .filter(|h| !disabled.contains(&h.name))
            .collect();
        Self {
            builtin,
            dictionaries,
        }
    }

    /// Base forms of `word`, without `word` itself.
    pub fn forms(&self, word: &str) -> Vec<String> {
        let w = word.trim();
        if w.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for h in &self.dictionaries {
            out.extend(h.stems(w));
        }
        if self.builtin {
            out.extend(builtin_candidates(w));
        }
        uniq(out)
            .into_iter()
            .filter(|f| !f.is_empty() && f != w)
            .collect()
    }
}
