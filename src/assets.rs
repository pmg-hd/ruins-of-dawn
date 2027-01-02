//! Assets embedded in the binary: same code on Windows and Android, no loose files.
include!(concat!(env!("OUT_DIR"), "/embedded.rs"));

/// `name` is relative to `assets/`, using `/`. Tests take the files they find in the directory `ASSETS_FROM`
/// instead, to look at new ones without building again.
pub fn load(name: &str) -> &'static [u8] {
    #[cfg(test)]
    if let Some(file) = std::env::var_os("ASSETS_FROM").and_then(|dir| std::fs::read(std::path::Path::new(&dir).join(name)).ok()) {
        return file.leak();
    }
    match FILES.binary_search_by(|(n, _)| (*n).cmp(name)) {
        Ok(i) => FILES[i].1,
        Err(_) => panic!("missing asset {name}"),
    }
}
pub fn exists(name: &str) -> bool {
    #[cfg(test)]
    if std::env::var_os("ASSETS_FROM").is_some_and(|dir| std::path::Path::new(&dir).join(name).exists()) { return true }
    FILES.binary_search_by(|(n, _)| (*n).cmp(name)).is_ok()
}
