#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
fn main() {
    if let Err(e) = main::app::Options::from_args(std::env::args().skip(1)).and_then(main::app::run) {
        main::app::fatal(&e);
        std::process::exit(1);
    }
}
