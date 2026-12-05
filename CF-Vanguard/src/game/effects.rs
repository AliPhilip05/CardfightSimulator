//! Strict, data-driven ability definitions. Printed prose remains reference text.
mod catalog;
mod commands;
mod compiler;
mod descriptions;
mod types;
use commands::*;
use compiler::*;
use serde::Deserialize;
use std::{collections::HashMap, path::PathBuf};
pub use types::*;
use types::{RawContinuousGrant, ScaledPower, VanguardBonus};
#[path = "effects_extended.rs"]
mod extended;

#[derive(Clone, Debug, Default)]
pub struct EffectCatalog {
    cards: HashMap<String, Vec<Ability>>,
    printings: HashMap<String, Vec<Ability>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCatalog {
    version: u32,
    cards: HashMap<String, Vec<RawAbility>>,
    #[serde(default)]
    printings: HashMap<String, Vec<RawAbility>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAbility {
    id: String,
    label: String,
    timing: String,
    zones: Vec<String>,
    phase: Option<String>,
    cost: Option<String>,
    #[serde(default)]
    conditions: Vec<String>,
    effects: Vec<String>,
    #[serde(default)]
    optional: bool,
    #[serde(default)]
    once_per_turn: bool,
    #[serde(default)]
    consume_on_resolution: bool,
    printed_index: Option<usize>,
    printed_text: Option<String>,
    unsupported: Option<String>,
}

#[cfg(test)]
mod tests;
