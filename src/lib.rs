pub mod anim; pub mod app; pub mod assets; pub mod audio; pub mod camera; pub mod chapter; pub mod character; pub mod combat; pub mod dualsense; pub mod enemies; pub mod game; pub mod mood; pub mod music;
pub mod gpu; pub mod i18n; pub mod input;
pub mod journal; pub mod loading; pub mod particles; pub mod player; pub mod render; pub mod types; pub mod ui; pub mod voice; pub mod world;
#[cfg(test)]
mod budget;

/// Entry point called by SDLActivity on Android.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn SDL_main(_argc: std::ffi::c_int, _argv: *mut *mut std::ffi::c_char) -> std::ffi::c_int {
    // A panic must not cross into C: it would look like the game vanished without a word.
    let run = std::panic::catch_unwind(|| app::run(Default::default())).unwrap_or_else(|p| {
        let text = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()));
        Err(text.unwrap_or_else(|| "panic".into()))
    });
    match run { Ok(()) => 0, Err(e) => { app::fatal(&e); 1 } }
}
