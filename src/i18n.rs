//! Localised text. Code only ever holds keys; strings live in `assets/i18n/<code>.json`.
use std::{collections::HashMap, sync::{LazyLock, atomic::{AtomicU8, Ordering}}};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)] pub enum Lang { #[default] En, Es }
impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Es];
    pub fn code(self) -> &'static str { match self { Lang::En => "en", Lang::Es => "es" } }
    /// Name of the language in that language, for the options menu.
    pub fn native_name(self) -> &'static str { match self { Lang::En => "English", Lang::Es => "Español" } }
    /// Accepts `es`, `es-AR`, `es_419`...
    pub fn from_code(c: &str) -> Option<Lang> {
        let base = c.split(['-', '_']).next()?.to_ascii_lowercase();
        Self::ALL.into_iter().find(|l| l.code() == base)
    }
}

type Table = HashMap<String, String>;
static TABLES: LazyLock<[Table; 2]> = LazyLock::new(|| Lang::ALL.map(|l| {
    serde_json::from_slice(crate::assets::load(&format!("i18n/{}.json", l.code()))).unwrap_or_else(|e| panic!("bad locale {}: {e}", l.code()))
}));
static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn set(l: Lang) { CURRENT.store(l as u8, Ordering::Relaxed) }
pub fn current() -> Lang { Lang::ALL[CURRENT.load(Ordering::Relaxed) as usize] }

/// Current language, then English, then the key itself so a missing string is visible instead of fatal.
pub fn t(key: &str) -> &str {
    let tables: &'static [Table; 2] = &TABLES;
    tables[current() as usize].get(key).or_else(|| tables[0].get(key)).map_or(key, |s| s.as_str())
}
/// Text in a given language, whatever the current one is.
pub fn t_in(l: Lang, key: &str) -> &str {
    let tables: &'static [Table; 2] = &TABLES;
    tables[l as usize].get(key).map_or(key, |s| s.as_str())
}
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
            Lang::from_code(&std::ffi::CStr::from_ptr((*l).language).to_string_lossy())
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
        const PREFIXES: [&str; 8] = ["ui.", "game.", "say.", "hint.", "prompt.", "objective.", "enemy.", "combat."];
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
    fn region_codes_resolve() { assert_eq!(Lang::from_code("es-AR"), Some(Lang::Es)); assert_eq!(Lang::from_code("fr"), None) }
}
