pub mod anim; pub mod app; pub mod assets; pub mod audio; pub mod camera; pub mod character; pub mod combat; pub mod enemies; pub mod game; pub mod mood; pub mod music;
pub mod gpu; pub mod i18n; pub mod input; pub mod particles; pub mod player; pub mod render; pub mod types; pub mod ui; pub mod voice; pub mod world;

/// Entry point called by SDLActivity on Android.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn SDL_main(_argc: std::ffi::c_int, _argv: *mut *mut std::ffi::c_char) -> std::ffi::c_int {
    match app::run(Default::default()) { Ok(()) => 0, Err(e) => { app::fatal(&e); 1 } }
}
