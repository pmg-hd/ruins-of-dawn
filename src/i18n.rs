//! Localised text. Code only ever holds keys; strings live in `assets/i18n/<code>.json`.
use std::{collections::HashMap, sync::{LazyLock, atomic::{AtomicU8, Ordering}}};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    /// The original Argentine translation and legacy `es` preference.
    Es,
    Es419,
}
impl Lang {
    pub const ALL: [Lang; 3] = [Lang::En, Lang::Es, Lang::Es419];
    pub fn code(self) -> &'static str {
        match self { Self::En => "en", Self::Es => "es-AR", Self::Es419 => "es-419" }
    }
    /// Name of the language in that language, for the options menu.
    pub fn native_name(self) -> &'static str { t_in(self, "ui.language_name") }
    /// Saved preferences and the command line historically used `es` for Argentina.
    pub fn from_code(c: &str) -> Option<Lang> {
        if c.eq_ignore_ascii_case("es") { return Some(Self::Es) }
        Self::from_device(c, "")
    }
    /// SDL may report a language with no region. Only Argentina opts into voseo.
    fn from_device(language: &str, country: &str) -> Option<Lang> {
        let mut parts = language.split(['-', '_', '.', '@']);
        let base = parts.next()?;
        if base.eq_ignore_ascii_case("en") { return Some(Self::En) }
        if !base.eq_ignore_ascii_case("es") { return None }
        let ar = country.eq_ignore_ascii_case("AR") || parts.any(|p| p.eq_ignore_ascii_case("AR"));
        Some(if ar { Self::Es } else { Self::Es419 })
    }
}

type Table = HashMap<String, String>;
type Catalogs = [Table; Lang::ALL.len()];
static TABLES: LazyLock<Catalogs> = LazyLock::new(|| Lang::ALL.map(|l| {
    let file = if l == Lang::Es { "es" } else { l.code() };
    serde_json::from_slice(crate::assets::load(&format!("i18n/{file}.json"))).unwrap_or_else(|e| panic!("bad locale {}: {e}", l.code()))
}));
static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn set(l: Lang) { CURRENT.store(l as u8, Ordering::Relaxed) }
pub fn current() -> Lang { Lang::ALL[CURRENT.load(Ordering::Relaxed) as usize] }

/// Use neutral Spanish before English for a missing regional translation.
fn lookup<'a>(tables: &'a Catalogs, l: Lang, key: &'a str) -> &'a str {
    if let Some(s) = tables[l as usize].get(key) { return s }
    #[cfg(debug_assertions)]
    if !key.is_empty() { eprintln!("missing translation ({}) for {key}", l.code()) }
    if l == Lang::Es && let Some(s) = tables[Lang::Es419 as usize].get(key) { return s }
    tables[Lang::En as usize].get(key).map_or(key, String::as_str)
}
#[cfg(test)]
pub fn keys() -> impl Iterator<Item = &'static str> { TABLES[0].keys().map(String::as_str) }
pub fn t(key: &str) -> &str { t_in(current(), key) }
/// Text in a given language, whatever the current one is.
pub fn t_in(l: Lang, key: &str) -> &str { lookup(&TABLES, l, key) }
/// Replaces `{name}` placeholders: `tf("hud.gems", &[("n", "3")])`.
pub fn tf(key: &str, args: &[(&str, &str)]) -> String {
    args.iter().fold(t(key).to_owned(), |s, (k, v)| s.replace(&format!("{{{k}}}"), v))
}

/// First system language we support, else English. Call after `sdl3::init`.
pub fn detect() -> Lang {
    use sdl3::sys::{locale::SDL_GetPreferredLocales, stdinc::SDL_free};
    let mut n = 0;
    unsafe {
        let list = SDL_GetPreferredLocales(&mut n);
        if list.is_null() { return Lang::En }
        let found = (0..n as usize).find_map(|i| {
            let l = *list.add(i);
            if l.is_null() || (*l).language.is_null() { return None }
            let language = std::ffi::CStr::from_ptr((*l).language).to_string_lossy();
            let country = if (*l).country.is_null() { "".into() } else {
                std::ffi::CStr::from_ptr((*l).country).to_string_lossy()
            };
            Lang::from_device(&language, &country)
        });
        SDL_free(list.cast());
        found.unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn placeholders(s: &str) -> Vec<&str> { let mut v: Vec<_> = s.split('{').skip(1).filter_map(|p| p.split('}').next()).collect(); v.sort(); v }
    #[test]
    fn locales_have_the_same_keys_and_placeholders() {
        let en = &TABLES[0];
        for l in Lang::ALL {
            let o = &TABLES[l as usize];
            let missing: Vec<_> = en.keys().filter(|k| !o.contains_key(*k)).chain(o.keys().filter(|k| !en.contains_key(*k))).collect();
            assert!(missing.is_empty(), "{}: keys not shared with en: {missing:?}", l.code());
            for (k, v) in o {
                assert!(!v.trim().is_empty(), "{}: {k} is empty", l.code());
                assert_eq!(placeholders(v), placeholders(&en[k]), "{}: placeholders of {k}", l.code());
            }
        }
    }
    /// Quoted strings that look like keys, outside comments.
    fn keys_in(source: &str) -> Vec<&str> {
        const PREFIXES: [&str; 10] = ["ui.", "game.", "say.", "hint.", "prompt.", "objective.", "enemy.", "combat.", "stealth.", "destination."];
        let code = source.lines().map(|l| l.split("//").next().unwrap_or_default());
        let quoted = code.flat_map(|l| l.split('"').skip(1).step_by(2));
        let plain = |s: &&str| s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '_') && !s.ends_with('.');
        quoted.filter(|s| PREFIXES.iter().any(|p| s.starts_with(p))).filter(plain).collect()
    }
    fn sources(folder: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() { sources(&p, out) } else if p.extension().is_some_and(|e| e == "rs") { out.push(p) }
        }
    }
    #[test]
    fn every_key_in_the_code_has_a_text() {
        let mut files = vec![];
        sources(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
        assert!(files.len() > 10);
        for f in files {
            let source = std::fs::read_to_string(&f).unwrap_or_default();
            // Test modules use made-up keys.
            let shipped = source.split("#[cfg(test)]").next().unwrap_or_default();
            let missing: Vec<_> = keys_in(shipped).into_iter().filter(|k| !TABLES[0].contains_key(*k)).collect();
            assert!(f.ends_with("tests.rs") || missing.is_empty(), "{}: no text for {missing:?}", f.display());
        }
    }
    #[test]
    fn region_codes_resolve() {
        for l in Lang::ALL {
            assert_eq!(Lang::from_code(l.code()), Some(l));
            assert_eq!(Lang::ALL.iter().filter(|other| other.native_name() == l.native_name()).count(), 1);
        }
        assert_eq!(Lang::from_code("es"), Some(Lang::Es));
        assert_eq!(Lang::from_code("es-AR"), Some(Lang::Es));
        assert_eq!(Lang::from_code("ES_419"), Some(Lang::Es419));
        assert_eq!(Lang::from_code("es_MX"), Some(Lang::Es419));
        assert_eq!(Lang::from_code("fr"), None);
        assert_eq!(Lang::from_device("es", "ar"), Some(Lang::Es));
        assert_eq!(Lang::from_device("es", ""), Some(Lang::Es419));
        assert_eq!(Lang::from_device("es", "ES"), Some(Lang::Es419));
        assert_eq!(Lang::from_device("en", "AR"), Some(Lang::En));
    }

    #[test]
    fn every_destination_has_a_card_without_fallback() {
        for lang in Lang::ALL {
            let table = &TABLES[lang as usize];
            let places = (0..=10).map(|id| format!("{id:02}")).chain(["court".to_owned()]);
            for id in places {
                for field in ["title", "region", "teaser", "relic"] {
                    let key = format!("destination.{id}.{field}");
                    assert!(table.contains_key(&key), "{lang:?} lacks {key}");
                }
            }
        }
    }

    #[test]
    fn spanish_fallback_is_one_way() {
        let mut tables = Catalogs::default();
        fn get(t: &Catalogs, l: Lang) -> &str { lookup(t, l, "sample") }
        tables[Lang::Es419 as usize].insert("sample".into(), "neutral".into());
        assert_eq!(get(&tables, Lang::En), "sample");
        tables[Lang::En as usize].insert("sample".into(), "English".into());
        assert_eq!(get(&tables, Lang::Es), "neutral");
        tables[Lang::Es419 as usize].clear();
        assert_eq!(get(&tables, Lang::Es), "English");
        assert_eq!(get(&tables, Lang::Es419), "English");
    }
}
