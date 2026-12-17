use serde::Deserialize;
use std::collections::BTreeMap;

/// Parsed contents of `json/characters/stats/needs.json`.
///
/// Needs are the motives of an NPC. Normal needs (Energy, Fun, ...)
/// are satisfied when high and drift toward 0 over time. Inverted needs
/// (Stress) are bad when high, drift toward 100, and interactions push them
/// back down with negative per-second effects.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct NeedsConfig {
	pub needs: Vec<String>,
	pub reduce_modifiers: BTreeMap<String, f32>,
	pub starting_values: BTreeMap<String, f32>,
	pub inverted: Vec<String>,
	pub thresholds: Thresholds,
}

impl Default for NeedsConfig {
	fn default() -> Self {
		NeedsConfig {
			needs: Vec::new(),
			reduce_modifiers: BTreeMap::new(),
			starting_values: BTreeMap::new(),
			inverted: Vec::new(),
			thresholds: Thresholds::default(),
		}
	}
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(default)]
pub struct Thresholds {
	/// Below this value a normal need becomes a goal candidate.
	pub goal: f32,
	/// At/below this value a normal need hard-interrupts current behavior.
	pub critical: f32,
	/// Above this value an inverted need becomes a goal candidate.
	pub inverted_goal: f32,
	/// At/above this value an inverted need hard-interrupts current behavior.
	pub inverted_critical: f32,
}

impl Default for Thresholds {
	fn default() -> Self {
		Thresholds {
			goal: 70.0,
			critical: 25.0,
			inverted_goal: 35.0,
			inverted_critical: 75.0,
		}
	}
}
