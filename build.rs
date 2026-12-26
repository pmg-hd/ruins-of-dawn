use std::{env, fmt::Write, fs, path::{Path, PathBuf}, process::Command};
fn walk(d: &Path, out: &mut Vec<PathBuf>) {
    println!("cargo:rerun-if-changed={}", d.display());
    for e in fs::read_dir(d).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() { walk(&p, out) } else { println!("cargo:rerun-if-changed={}", p.display()); out.push(p) }
    }
}
/// The linker prefers libstdc++-6.dll, which players do not have. In a folder of its own it only finds the static library.
fn static_cpp_library() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("static");
    fs::create_dir_all(&out).unwrap();
    for name in ["libstdc++.a", "libwinpthread.a"] {
        let found = Command::new("x86_64-w64-mingw32-g++").arg(format!("-print-file-name={name}")).output().expect("mingw-w64");
        fs::copy(String::from_utf8(found.stdout).unwrap().trim(), out.join(name)).unwrap();
    }
    println!("cargo:rustc-link-search=native={}", out.display());
}
fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-arg-cdylib=-Wl,-z,max-page-size=16384");
        // The mesh simplifier is C++, and the libstdc++ of Android lacks most of what that needs: it comes from the NDK.
        println!("cargo:rustc-link-arg-cdylib=-lc++_static");
        println!("cargo:rustc-link-arg-cdylib=-lc++abi");
        // Fail here instead of on the phone when anything is missing.
        println!("cargo:rustc-link-arg-cdylib=-Wl,-z,defs");
    }
    if env::var("TARGET").as_deref() == Ok("x86_64-pc-windows-gnu") {
        static_cpp_library();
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
