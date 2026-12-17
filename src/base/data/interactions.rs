use crate::base::goap::{CompareOp, Condition};
use serde::Deserialize;
use std::collections::BTreeMap;

/// Parsed contents of `json/objects/interactions.json`.
///
/// Smart objects advertise their interactions to the AI, example:
/// The world is scanned for nodes whose name matches a key in the
/// JSON, and every interaction's per-second effects become planner actions.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct InteractionsFile {
	/// Object name (== scene node name) -> definition.
	#[serde(default)]
	pub objects: BTreeMap<String, ObjectDef>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct ObjectDef {
	/// Fallback area-effect radius when the node has no readable sphere shape.
	pub radius: Option<f32>,
	pub interactions: Vec<InteractionDef>,
	pub area_effects: Vec<AreaEffectDef>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct InteractionDef {
	pub name: String,
	/// Max horizontal distance (meters) at which the interaction can run.
	pub range: f32,
	/// Flat extra cost (seconds) on top of the interaction duration.
	pub cost: f32,
	/// Hard cap on how long one execution may last.
	pub max_time: f32,
	/// Property changes applied every second while interacting.
	pub per_second: BTreeMap<String, f32>,
	/// Requirements checked by the planner before the action can be used.
	pub preconditions: Vec<ConditionDef>,
	/// Early-exit conditions checked while the interaction runs.
	pub stop_when: Vec<ConditionDef>,
}

impl Default for InteractionDef {
	fn default() -> Self {
		InteractionDef {
			name: String::new(),
			range: 1.0,
			cost: 0.0,
			max_time: 20.0,
			per_second: BTreeMap::new(),
			preconditions: Vec::new(),
			stop_when: Vec::new(),
		}
	}
}

/// JSON form of a condition; `op` is "at_least" / "at_most".
#[derive(Debug, Clone, Deserialize)]
pub struct ConditionDef {
	pub property: String,
	pub op: String,
	pub value: f32,
}

impl ConditionDef {
	pub fn to_condition(&self) -> Condition {
		let op = CompareOp::from_str(&self.op).unwrap_or(CompareOp::AtLeast);
		Condition {
			property: self.property.clone(),
			op,
			value: self.value,
		}
	}
}

/// Passive effect applied to any NPC inside the object's radius.
#[derive(Debug, Clone, Deserialize)]
pub struct AreaEffectDef {
	pub property: String,
	pub base_rate: f32,
	/// "proximity" scales linearly by distance to the object center.
	#[serde(default = "default_area_mode")]
	pub mode: String,
}

fn default_area_mode() -> String {
	"proximity".to_string()
}
