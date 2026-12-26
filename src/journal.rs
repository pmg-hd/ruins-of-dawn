//! `log.txt` next to the options, on a PC: what happened until the game ended, also when it ended badly.
use sdl3::log::{Category, Priority};
use std::{fs::File, io::Write, path::PathBuf, sync::{Mutex, OnceLock}, time::Instant};

static FILE: OnceLock<(Mutex<File>, Instant)> = OnceLock::new();

pub fn folder() -> Option<PathBuf> { sdl3::filesystem::get_pref_path("RuinsOfDawn", "ruins-of-dawn").ok() }

/// Everything that SDL logs goes to the file as well from now on. The one of the last time stays as `log-previous.txt`.
pub fn open() {
    let Some(path) = folder().map(|f| f.join("log.txt")) else { return };
    let _ = std::fs::rename(&path, path.with_file_name("log-previous.txt"));
    let Ok(file) = File::create(&path) else { return };
    if FILE.set((Mutex::new(file), Instant::now())).is_err() { return }
    sdl3::log::set_output_function(|_: Priority, _: Category, msg: &str| note(msg));
    std::panic::set_hook(Box::new(|p| {
        note(&format!("fatal: {p}\n{}", std::backtrace::Backtrace::force_capture()));
        // Other threads may fail without the game ending.
        if std::thread::current().name() == Some("main") { crate::app::fatal(&p.to_string()) }
    }));
    #[cfg(windows)]
    native::watch();
}

fn note(msg: &str) {
    // Without a console there is nowhere to print to, which must not matter.
    let _ = writeln!(std::io::stderr(), "{msg}");
    let Some((file, start)) = FILE.get() else { return };
    // A crash while another thread writes must not wait for it.
    if let Ok(mut f) = file.try_lock() { let _ = writeln!(f, "{:9.3} {msg}", start.elapsed().as_secs_f32()); }
}

/// Crashes outside of Rust, as in a graphics driver.
#[cfg(windows)]
mod native {
    use std::ffi::c_void;
    #[repr(C)]
    struct Record { code: u32, flags: u32, next: *const Record, address: *const c_void }
    #[repr(C)]
    struct Pointers { record: *const Record, context: *const c_void }
    type Filter = unsafe extern "system" fn(*const Pointers) -> i32;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetUnhandledExceptionFilter(f: Option<Filter>) -> *const c_void;
        fn GetModuleHandleExW(flags: u32, address: *const c_void, module: *mut *const c_void) -> i32;
        fn GetModuleFileNameW(module: *const c_void, name: *mut u16, size: u32) -> u32;
    }

    pub fn watch() { unsafe { SetUnhandledExceptionFilter(Some(tell)); } }

    /// Notes the code and which library it was in, then leaves the rest to Windows.
    unsafe extern "system" fn tell(p: *const Pointers) -> i32 {
        const BY_ADDRESS: u32 = 4;
        const NO_COUNT: u32 = 2;
        const GO_ON: i32 = 0;
        let record = unsafe { &*(*p).record };
        let (mut module, mut name) = (std::ptr::null(), [0u16; 260]);
        let n = unsafe {
            GetModuleHandleExW(BY_ADDRESS | NO_COUNT, record.address, &mut module);
            GetModuleFileNameW(module, name.as_mut_ptr(), name.len() as u32)
        };
        let offset = (record.address as usize).wrapping_sub(module as usize);
        super::note(&format!("fatal: exception {:#x} in {} at {offset:#x}", record.code, String::from_utf16_lossy(&name[..n as usize])));
        GO_ON
    }
}
