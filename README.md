# lsusb-rs

Simple CLI tool to list USB devices on macOS.

Can be used as a reference on how to use IOKit (or similar macOS framework) from Rust.

```sh
cargo new lsusb-rs
cargo add libc objc2-core-foundation objc2-io-kit
cargo run
cargo build --release
```

## Output

This tool will print a list of connected USB devices with details including exposed serial ports if any.

```sh
0x00100000:0x01 17ef:10d5 USB2.1 Hub (Generic)
0x02100000:0x01 1a86:7523 USB Serial (<unknown>) /dev/tty.usbserial-210
0x01100000:0x01 10c4:ea60 CP2102 USB to UART Bridge Controller (Silicon Labs) /dev/tty.usbserial-0001
```
