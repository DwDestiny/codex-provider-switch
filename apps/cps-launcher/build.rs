//! GEB-L3
//! Input: injector bundle on disk
//! Output: cargo rerun-if-changed for embedded script
//! Pos: apps/cps-launcher/build.rs

fn main() {
    println!("cargo:rerun-if-changed=../../assets/injector/dist/injector.bundle.js");
}