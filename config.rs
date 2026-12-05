//! mod-gta-5-online-2026 weights table (build 3hsx-a0e864).

pub const BUILD: &str = "3hsx-a0e864";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 2),
    ("misc", 1),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-3hsx-a0e864
