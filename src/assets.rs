//! Assets embedded in the binary: same code on Windows and Android, no loose files.
include!(concat!(env!("OUT_DIR"), "/embedded.rs"));

/// `name` is relative to `assets/`, using `/`.
pub fn load(name: &str) -> &'static [u8] {
    match FILES.binary_search_by(|(n, _)| (*n).cmp(name)) {
        Ok(i) => FILES[i].1,
        Err(_) => panic!("missing asset {name}"),
    }
}
pub fn exists(name: &str) -> bool { FILES.binary_search_by(|(n, _)| (*n).cmp(name)).is_ok() }
