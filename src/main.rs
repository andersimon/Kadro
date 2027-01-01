//! Kadro standalone entry point.
//!
//! The full extracted studio modules live in `src/studio/` and are kept intact
//! from `kiri` while shared helpers (`claves`, `tema`, `i18n`, `proceso`) are
//! decoupled into Kadro-local adapters.

fn main() {
    println!("Kadro v{} — video studio extracted from kiri.", env!("CARGO_PKG_VERSION"));
    println!("Studio sources are staged in src/studio/; see README.md for decoupling steps.");
}
