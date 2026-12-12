//! Anki (0.3.6): a word and its article become a card through AnkiConnect —
//! the same request as the Python edition's `dictz/services/anki.py`.

use serde_json::{json, Value};

use crate::exchange::escape;

/// The card settings (`anki.*`).
#[derive(Debug, Clone, Default)]
pub struct Settings {
    /// `anki.url`
    pub url: String,
    /// `anki.deck`
    pub deck: String,
    /// `anki.model`
    pub model: String,
    /// `anki.front_field`
    pub front_field: String,
    /// `anki.back_field`
    pub back_field: String,
    /// `anki.tags`
    pub tags: String,
    /// `anki.allow_duplicates`
    pub allow_duplicates: bool,
}

fn or<'a>(s: &'a str, d: &'a str) -> &'a str {
    if s.is_empty() {
        d
    } else {
        s
    }
}

/// The article text as the card's back (HTML).
pub fn note_back(text: &str) -> String {
    escape(text.trim()).replace('\n', "<br>")
}

/// AnkiConnect's `addNote` request.
pub fn note_request(s: &Settings, front: &str, back_html: &str) -> Value {
    let tags: Vec<String> = s
        .tags
        .replace(',', " ")
        .split_whitespace()
        .map(String::from)
        .collect();
    let mut fields = serde_json::Map::new();
    fields.insert(or(&s.front_field, "Front").into(), Value::from(front));
    fields.insert(or(&s.back_field, "Back").into(), Value::from(back_html));
    json!({
        "action": "addNote",
        "version": 6,
        "params": {"note": {
            "deckName": or(&s.deck, "Default"),
            "modelName": or(&s.model, "Basic"),
            "fields": fields,
            "options": {"allowDuplicate": s.allow_duplicates, "duplicateScope": "deck"},
            "tags": tags,
        }},
    })
}

/// AnkiConnect's error (`None` = the card was added).
pub fn answer_error(text: &str) -> Option<String> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(m)) => match m.get("error") {
            None | Some(Value::Null) | Some(Value::Bool(false)) => None,
            Some(Value::String(e)) if e.is_empty() => None,
            Some(Value::String(e)) => Some(e.clone()),
            Some(o) => Some(o.to_string()),
        },
        Ok(_) => None,
        Err(_) => {
            let t: String = text.trim().chars().take(200).collect();
            Some(if t.is_empty() { "?".into() } else { t })
        }
    }
}

/// Send the card; `None` when it was added, else why not.
pub fn add_note(s: &Settings, front: &str, back_html: &str) -> Option<String> {
    let body = note_request(s, front, back_html).to_string();
    let url = or(s.url.trim(), "http://127.0.0.1:8765").to_string();
    let t = std::time::Duration::from_secs(6);
    let agent = crate::tls::agent_builder()
        .timeout_connect(t)
        .timeout_read(t)
        .build();
    match agent
        .post(&url)
        .set("Content-Type", "application/json")
        .send_string(&body)
    {
        Ok(r) => answer_error(&r.into_string().unwrap_or_default()),
        Err(e) => Some(format!("AnkiConnect: {e}")),
    }
}
