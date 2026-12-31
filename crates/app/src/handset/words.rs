use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::lang::{Key, Lang};

fn table() -> &'static BTreeMap<String, Key> {
    static T: OnceLock<BTreeMap<String, Key>> = OnceLock::new();
    T.get_or_init(|| Key::ALL.iter().map(|k| (format!("{k:?}"), *k)).collect())
}

pub fn names() -> Vec<String> {
    Key::ALL.iter().map(|k| format!("{k:?}")).collect()
}

pub fn key_of(name: &str) -> Option<Key> {
    table().get(name).copied()
}

pub fn on_a_phone(said: &str) -> String {
    said.replace("this computer", "this phone")
}

pub fn word(lang: Lang, name: &str) -> (String, bool) {
    match key_of(name) {
        Some(k) => {
            let (zh, en) = crate::lang::both(k);
            (if lang == Lang::Zh { zh.to_string() } else { on_a_phone(en) }, true)
        }
        None => (format!("⟦{name}⟧"), false),
    }
}

pub fn qr_modules(text: &str) -> Vec<Vec<bool>> {
    crate::qr::encode(text.as_bytes()).map(|c| c.modules).unwrap_or_default()
}
