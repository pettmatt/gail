use super::condition::Condition;
use super::state::{WorldState, POS_X, POS_Y, POS_Z};
use crate::base::data::interactions::InteractionDef;
use godot::prelude::Vector3;
use std::collections::BTreeMap;

/// What the action physically does. MoveTo relocates the NPC (and the at-flag),
/// Interact applies per-second rates for an estimated duration.
#[derive(Debug, Clone)]
pub enum ActionKind {
	MoveTo {
		object: usize,
		object_name: String,
		position: Vector3,
	},
	Interact {
		object: usize,
		interaction: usize,
		object_name: String,
		per_second: BTreeMap<String, f32>,
		max_time: f32,
	},
}

/// A planner action: preconditions over the world state plus simulated effects.
/// Costs are expressed in seconds (travel time / interaction duration), so the
/// cheapest plan is the fastest way to satisfy the goal.
#[derive(Debug, Clone)]
pub struct Action {
	pub id: String,
	pub kind: ActionKind,
	pub preconditions: Vec<Condition>,
	pub base_cost: f32,
}

impl Action {
	/// "Walk to object" action. Always applicable; effects: position + at-flag.
	pub fn move_to(object: usize, object_name: &str, position: Vector3) -> Self {
		Action {
			id: format!("MoveTo({})", object_name),
			kind: ActionKind::MoveTo {
				object,
				object_name: object_name.to_string(),
				position,
			},
			preconditions: Vec::new(),
			base_cost: 0.5,
		}
	}

	/// "Use object's interaction" action. Requires standing at the object,
	/// plus whatever preconditions the JSON defines (Energy >= 60).
	pub fn interact(object: usize, interaction: usize, object_name: &str, def: &InteractionDef) -> Self {
		let mut preconditions = vec![Condition::at_least(&format!("at_{}", object_name), 1.0)];
		preconditions.extend(def.preconditions.iter().map(|c| c.to_condition()));

		Action {
			id: format!("{}({})", def.name, object_name),
			kind: ActionKind::Interact {
				object,
				interaction,
				object_name: object_name.to_string(),
				per_second: def.per_second.clone(),
				max_time: def.max_time,
			},
			preconditions,
			base_cost: def.cost,
		}
	}

	pub fn preconditions_met(&self, state: &WorldState) -> bool {
		self.preconditions.iter().all(|c| c.is_satisfied(state))
	}

	/// Applies the action to `state` and returns the successor state plus the
	/// action's cost in seconds. For interactions the duration is estimated by
	/// how long the rates take to reach the goal's target value (capped at
	/// max_time) "how long until condition is better" math.
	pub fn simulate(&self, state: &WorldState, goal_condition: &super::condition::Condition, speed: f32) -> Option<(WorldState, f32)> {
		match &self.kind {
			ActionKind::MoveTo { position, .. } => {
				let mut next = state.clone();

				let from = Vector3::new(state.get(POS_X), state.get(POS_Y), state.get(POS_Z));
				let dx = position.x - from.x;
				let dz = position.z - from.z;
				let distance = (dx * dx + dz * dz).sqrt();
				next.set_position(position.x, position.y, position.z);

				if let ActionKind::MoveTo { object_name, .. } = &self.kind {
					next.set_at(object_name);
				}

				Some((next, distance / speed.max(0.001) + self.base_cost))
			}
			ActionKind::Interact { per_second, max_time, .. } => {
				let mut duration = *max_time;
				let mut reaches_goal_target = false;

				if let Some(rate) = per_second.get(&goal_condition.property) {
					let current = state.get(&goal_condition.property);
					let delta_needed = goal_condition.value - current;
					if *rate != 0.0 {
						let time = delta_needed / *rate;
						// Only shorten the action when the rates actually push
						// the goal property toward its target.
						if time > 0.0 && time <= *max_time {
							duration = time;
							reaches_goal_target = true;
						}
					}
				}

				let mut next = state.clone();
				for (property, rate) in per_second {
					next.add(property, *rate * duration);
				}
				// Pin the goal property to its exact target instead of relying
				// on rate*duration float math, which can land a hair under the
				// target and produce bogus zero-length follow-up steps.
				if reaches_goal_target {
					next.set(&goal_condition.property, goal_condition.value);
				}

				Some((next, duration + self.base_cost))
			}
		}
	}
}
