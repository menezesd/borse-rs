# borse-rs

Rust port of `borse`, a terminal practice app for braille, Morse code,
semaphore, and A1Z26.

The Rust version uses a cross-platform terminal backend and keeps parity with
the Python app's word selection, display strings, progress/config files, share
text, and Morse WAV generation.

## Build

```sh
cargo build --release
```

## Windows x86 build

```sh
cargo build --release --target i686-pc-windows-gnu
```

The Windows executable is written to:

```text
target/i686-pc-windows-gnu/release/borse.exe
```

## Test

```sh
cargo test
```
