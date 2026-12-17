// Goal-Oriented Action Planning core, modeled after the GOAP architecture
// described in Game AI Pro 3, with the state/transition machinery done properly:
//
//   * a WorldState is a set of typed key-value properties (needs, at-flags, position),
//   * actions have preconditions and simulated effects (they clone-and-mutate states),
//   * the planner is a uniform-cost search (Dijkstra / A* with h = 0) over world states,
//   * a goal is just a condition that must hold in the resulting state.
//
// This keeps the search optimal for small action sets and makes multi-step plans
// ("sleep first to regain energy, then go work") fall out of the algorithm.

use std::collections::{BTreeMap, HashSet};
use std::hash::{Hash, Hasher, DefaultHasher};

/// Prefix for properties that mark "the NPC is standing at object X".
pub const AT_PREFIX: &str = "at_";

/// Hidden position properties used by the planner to price MoveTo steps.
pub const POS_X: &str = "_pos_x";
pub const POS_Y: &str = "_pos_y";
pub const POS_Z: &str = "_pos_z";

/// A set of world properties. BTreeMap gives deterministic iteration order,
/// which the state hashing used by the planner relies on.
#[derive(Debug, Clone, Default)]
pub struct WorldState {
	values: BTreeMap<String, f32>,
}

impl WorldState {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn get(&self, key: &str) -> f32 {
		self.values.get(key).copied().unwrap_or(0.0)
	}

	pub fn set(&mut self, key: &str, value: f32) {
		self.values.insert(key.to_string(), value);
	}

	pub fn add(&mut self, key: &str, delta: f32) {
		self.set(key, self.get(key) + delta);
	}

	pub fn clamp(&mut self, key: &str, min: f32, max: f32) {
		if self.values.contains_key(key) {
			self.set(key, self.get(key).clamp(min, max));
		}
	}

	/// Stable hash used as a transposition key by the planner search.
	pub fn hash(&self) -> u64 {
		let mut hasher = DefaultHasher::new();
		for (key, value) in &self.values {
			key.hash(&mut hasher);
			value.to_bits().hash(&mut hasher);
		}
		hasher.finish()
	}

	/// Debug helper: need-like properties (skips hidden planner keys).
	pub fn format_properties(&self) -> String {
		self.values
			.iter()
			.filter(|(k, _)| !k.starts_with('_') && !k.starts_with(AT_PREFIX))
			.map(|(k, v)| format!("{}: {:.0}", k, v))
			.collect::<Vec<_>>()
			.join(", ")
	}

	/// Seeds position properties from the agent's real position.
	pub fn set_position(&mut self, x: f32, y: f32, z: f32) {
		self.set(POS_X, x);
		self.set(POS_Y, y);
		self.set(POS_Z, z);
	}

	/// Sets the "standing at object" flag, clearing any previous one.
	pub fn set_at(&mut self, object_name: &str) {
		for key in self.keys_with_prefix() {
			self.set(&key, 0.0);
		}
		self.set(&format!("{}{}", AT_PREFIX, object_name), 1.0);
	}

	fn keys_with_prefix(&self) -> Vec<String> {
		self.values
			.keys()
			.filter(|k| k.starts_with(AT_PREFIX))
			.cloned()
			.collect()
	}
}
