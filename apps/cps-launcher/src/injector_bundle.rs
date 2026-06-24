//! GEB-L3
//! Input: built assets/injector/dist/injector.bundle.js at compile time
//! Output: static script source for CDP injection
//! Pos: apps/cps-launcher/src/injector_bundle.rs

const BUNDLE: &str = include_str!("../../../assets/injector/dist/injector.bundle.js");

pub fn script() -> &'static str {
    BUNDLE
}