pub mod a1z26;
pub mod audio;
pub mod braille;
pub mod config;
pub mod game;
pub mod migrate;
pub mod morse;
pub mod progress;
pub mod python_rng;
pub mod semaphore;
pub mod share;
pub mod words;

#[cfg(all(windows, target_arch = "x86", target_env = "gnu"))]
#[unsafe(no_mangle)]
pub extern "C" fn _Unwind_Resume() -> ! {
    std::process::abort()
}
