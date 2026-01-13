# lsusb-rs

Simple CLI tool to list USB devices on macOS.

Can be used as a reference on how to use IOKit (or similar macOS framework) from Rust.

```sh
cargo new lsusb-rs
cargo add libc objc2-core-foundation objc2-io-kit
cargo run
cargo build --release
```
