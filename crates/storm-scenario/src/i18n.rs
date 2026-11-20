//! Texts of the interface and of the logs in French and English (lot P9.2, decision 4).
//!
//! One dictionary per language, `data/i18n/<lang>.toml`, flat (`"key" = "text"`), with
//! numbered placeholders `{0}`, `{1}`… It is compiled into the program and serves both the
//! command line and the application, which hands it to its pages (`ui_dict`).
//!
//! The engine and the AI keep no text of their own: what they record for people to read is
//! a *message*, `@key|arg|arg…`, translated when shown. An argument that starts with `~` is
//! itself a key (`~roe.free`); any other argument is shown as is (names, numbers). Text
//! without the leading `@` (older saves, scenario names) is shown unchanged.

use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang { #[default] Fr, En }

impl Lang {
    pub fn parse(s: &str) -> Lang { if s.eq_ignore_ascii_case("en") { Lang::En } else { Lang::Fr } }
    pub fn code(self) -> &'static str { match self { Lang::Fr => "fr", Lang::En => "en" } }
}

const FR: &str = include_str!("../../../data/i18n/fr.toml");
const EN: &str = include_str!("../../../data/i18n/en.toml");

fn load(src: &str) -> BTreeMap<String, String> {
    let t: toml::Table = src.parse().expect("i18n dictionary is valid TOML");
    t.into_iter().filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_string()))).collect()
}

/// The whole dictionary of a language.
pub fn dict(lang: Lang) -> &'static BTreeMap<String, String> {
    static D: OnceLock<[BTreeMap<String, String>; 2]> = OnceLock::new();
    let d = D.get_or_init(|| [load(FR), load(EN)]);
    &d[match lang { Lang::Fr => 0, Lang::En => 1 }]
}

/// The text of `key` with its placeholders filled; the key itself when it is missing
/// (French serves as the fallback for a key missing in English).
pub fn tr(lang: Lang, key: &str, args: &[&str]) -> String {
    let text = dict(lang).get(key).or_else(|| dict(Lang::Fr).get(key));
    let Some(text) = text else { return key.to_string() };
    let mut out = text.clone();
    for (i, a) in args.iter().enumerate() { out = out.replace(&format!("{{{i}}}"), a); }
    out
}

/// A message (`@key|arg…`) in words; other text unchanged.
pub fn msg(lang: Lang, s: &str) -> String {
    let Some(body) = s.strip_prefix('@') else { return s.to_string() };
    let mut parts = body.split('|');
    let key = parts.next().unwrap_or_default();
    let args: Vec<String> = parts.map(|a| match a.strip_prefix('~') { Some(k) => tr(lang, k, &[]), None => a.to_string() }).collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    tr(lang, key, &refs)
}

/// Build a message: `message("ai.mission_cancelled", &[&name])`. Arguments must not hold `|`.
pub fn message(key: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut s = format!("@{key}");
    for a in args { s.push('|'); s.push_str(&a.to_string().replace('|', "/")); }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_languages_have_the_same_keys() {
        let fr: Vec<&String> = dict(Lang::Fr).keys().collect();
        let en: Vec<&String> = dict(Lang::En).keys().collect();
        let missing_en: Vec<_> = fr.iter().filter(|k| !dict(Lang::En).contains_key(**k)).collect();
        let missing_fr: Vec<_> = en.iter().filter(|k| !dict(Lang::Fr).contains_key(**k)).collect();
        assert!(missing_en.is_empty() && missing_fr.is_empty(), "missing in en: {missing_en:?}; missing in fr: {missing_fr:?}");
    }

    #[test]
    fn messages_are_translated() {
        let m = message("ai.mission_new_for", &[&"CAP-3", &2, &"~roe.free"]);
        assert_eq!(msg(Lang::En, "plain"), "plain");
        assert_eq!(tr(Lang::Fr, "no.such.key", &[]), "no.such.key");
        assert!(!msg(Lang::Fr, &m).contains('~'));
    }
}
