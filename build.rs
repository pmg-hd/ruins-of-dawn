use std::{env, fmt::Write, fs, path::{Path, PathBuf}};
fn walk(d: &Path, out: &mut Vec<PathBuf>) {
    println!("cargo:rerun-if-changed={}", d.display());
    for e in fs::read_dir(d).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() { walk(&p, out) } else { println!("cargo:rerun-if-changed={}", p.display()); out.push(p) }
    }
}
fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-arg-cdylib=-Wl,-z,max-page-size=16384");
    }
    // Does nothing unless the target is Windows.
    println!("cargo:rerun-if-changed=windows");
    embed_resource::compile_for("windows/ruins-of-dawn.rc", ["ruins-of-dawn"], embed_resource::NONE).manifest_optional().unwrap();
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets");
    let mut files = Vec::new();
    walk(&root, &mut files);
    let mut v: Vec<(String, PathBuf)> = files.into_iter()
        .map(|p| (p.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/"), p)).collect();
    v.sort();
    let mut s = String::from("static FILES: &[(&str, &[u8])] = &[\n");
    for (n, p) in v { writeln!(s, "({n:?}, include_bytes!({:?})),", p.to_string_lossy()).unwrap(); }
    s.push_str("];\n");
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("embedded.rs"), s).unwrap();
}
