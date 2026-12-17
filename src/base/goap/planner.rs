use super::action::{Action, ActionKind};
use super::goal::Goal;
use super::state::WorldState;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

/// Search limits. The action space is tiny (a handful of objects with a handful
/// of interactions), so generous defaults cost microseconds.
#[derive(Debug, Clone, Copy)]
pub struct SearchLimits {
	pub max_depth: usize,
	pub max_expansions: usize,
}

/// One executable step of a plan.
#[derive(Debug, Clone, PartialEq)]
pub enum PlanStep {
	MoveTo { object: usize },
	Interact { object: usize, interaction: usize, estimated_duration: f32 },
}

impl PlanStep {
	pub fn describe(&self, object_keys: &[String]) -> String {
		match self {
			PlanStep::MoveTo { object } => format!("MoveTo {}", object_keys.get(*object).map(|s| s.as_str()).unwrap_or("?")),
			PlanStep::Interact { object, interaction, estimated_duration } => format!(
				"Interact {}#{} ~{:.1}s",
				object_keys.get(*object).map(|s| s.as_str()).unwrap_or("?"),
				interaction,
				estimated_duration
			),
		}
	}
}

/// A sequence of steps that drives the world state into the goal condition.
#[derive(Debug, Clone)]
pub struct Plan {
	pub goal: Goal,
	pub total_cost: f32,
	pub steps: Vec<PlanStep>,
}

impl Plan {
	pub fn describe(&self, object_keys: &[String]) -> String {
		let steps = self
			.steps
			.iter()
			.map(|s| s.describe(object_keys))
			.collect::<Vec<_>>()
			.join(" -> ");
		format!("goal [{}] cost {:.1}s: {}", self.goal.describe(), self.total_cost, steps)
	}
}

/// Priority-queue wrapper: lowest cost first.
struct SearchNode {
	cost: f32,
	state: WorldState,
	path: Vec<(usize, f32)>, // (action index, step cost)
}

impl PartialEq for SearchNode {
	fn eq(&self, other: &Self) -> bool {
		self.cost == other.cost
	}
}
impl Eq for SearchNode {}
impl PartialOrd for SearchNode {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}
impl Ord for SearchNode {
	fn cmp(&self, other: &Self) -> Ordering {
		// BinaryHeap is a max-heap; reverse so cheapest pops first.
		other.cost.partial_cmp(&self.cost).unwrap_or(Ordering::Equal)
	}
}

/// Uniform-cost search (Dijkstra) over world states. Optimal for small action
/// sets and correct about action chaining, which the previous implementation
/// was not: preconditions are checked per expanded state, effects are applied
/// to cloned states, and a transposition table prevents re-expanding states
/// that were already reached more cheaply.
pub fn find_plan(
	start: &WorldState,
	actions: &[Action],
	goal: &Goal,
	limits: &SearchLimits,
	need_keys: &HashSet<String>,
	movement_speed: f32,
) -> Option<Plan> {
	if goal.condition.is_satisfied(start) {
		return None; // Nothing to plan for.
	}

	let mut open: BinaryHeap<SearchNode> = BinaryHeap::new();
	let mut best_cost: HashMap<u64, f32> = HashMap::new();

	open.push(SearchNode {
		cost: 0.0,
		state: start.clone(),
		path: Vec::new(),
	});

	let mut expansions = 0;

	while let Some(node) = open.pop() {
		let state_hash = node.state.hash();
		if let Some(&recorded) = best_cost.get(&state_hash) {
			if recorded < node.cost {
				continue; // Stale queue entry.
			}
		}

		if goal.condition.is_satisfied(&node.state) {
			return Some(build_plan(goal, actions, &node));
		}

		if node.path.len() >= limits.max_depth {
			continue;
		}

		expansions += 1;
		if expansions > limits.max_expansions {
			break;
		}

		for (index, action) in actions.iter().enumerate() {
			if !action.preconditions_met(&node.state) {
				continue;
			}

			// The goal condition is only used to estimate interaction
			// durations; step costs are computed by simulate().
			let Some((mut next_state, step_cost)) =
				action.simulate(&node.state, &goal.condition, movement_speed)
			else {
				continue;
			};

			// Needs stay within 0..100 in simulated futures.
			for need in need_keys {
				next_state.clamp(need, 0.0, 100.0);
			}

			let new_cost = node.cost + step_cost;
			let next_hash = next_state.hash();
			if let Some(&recorded) = best_cost.get(&next_hash) {
				if recorded <= new_cost {
					continue;
				}
			}
			best_cost.insert(next_hash, new_cost);

			let mut path = node.path.clone();
			path.push((index, step_cost));
			open.push(SearchNode {
				cost: new_cost,
				state: next_state,
				path,
			});
		}
	}

	None
}

fn build_plan(goal: &Goal, actions: &[Action], node: &SearchNode) -> Plan {
	let mut steps = Vec::with_capacity(node.path.len());
	for (index, cost) in &node.path {
		match &actions[*index].kind {
			ActionKind::MoveTo { object, .. } => steps.push(PlanStep::MoveTo { object: *object }),
			ActionKind::Interact { object, interaction, .. } => steps.push(PlanStep::Interact {
				object: *object,
				interaction: *interaction,
									 estimated_duration: *cost,
				}),
		}
	}

	Plan {
		goal: goal.clone(),
		total_cost: node.cost,
		steps,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::base::data::interactions::{ConditionDef, InteractionDef};
	use crate::base::goap::Condition;
	use godot::prelude::Vector3;
	use std::collections::BTreeMap;

	fn interaction(name: &str, per_second: &[(&str, f32)], max_time: f32, preconditions: &[(&str, &str, f32)]) -> InteractionDef {
		InteractionDef {
			name: name.to_string(),
			range: 1.0,
			cost: 0.0,
			max_time,
			per_second: per_second.iter().map(|(k, v)| (k.to_string(), *v)).collect::<BTreeMap<_, _>>(),
			preconditions: preconditions
				.iter()
				.map(|(p, op, v)| ConditionDef { property: p.to_string(), op: op.to_string(), value: *v })
				.collect(),
			stop_when: Vec::new(),
		}
	}

	fn start_state(energy: f32, fulfillment: f32) -> WorldState {
		let mut state = WorldState::new();
		state.set("Energy", energy);
		state.set("Fulfillment", fulfillment);
		state.set_position(0.0, 0.0, 0.0);
		state
	}

	fn needs() -> HashSet<String> {
		["Energy", "Fulfillment"].iter().map(|s| s.to_string()).collect()
	}

	fn limits() -> SearchLimits {
		SearchLimits { max_depth: 6, max_expansions: 500 }
	}

	fn test_actions() -> Vec<Action> {
		let sleep = interaction("Sleep", &[("Energy", 3.0)], 60.0, &[]);
		let work = interaction(
			"Work",
			&[("Fulfillment", 1.0), ("Energy", -1.0)],
			45.0,
		&[("Energy", "at_least", 60.0)],
		);
		vec![
			Action::move_to(0, "Rest", Vector3::new(0.0, 0.9, 8.35)),
			Action::interact(0, 0, "Rest", &sleep),
			Action::move_to(1, "Work", Vector3::new(9.0, 1.1, 0.0)),
			Action::interact(1, 0, "Work", &work),
		]
	}

	#[test]
	fn single_action_plan_reaches_goal() {
		// Energy 45 -> 70 needs (70-45)/3 = 8.3s of sleep.
		let goal = Goal {
			need: "Energy".into(),
			condition: Condition::at_least("Energy", 70.0),
			urgency: 0.4,
			critical: false,
		};
		let plan = find_plan(&start_state(45.0, 70.0), &test_actions(), &goal, &limits(), &needs(), 3.0);

		let plan = plan.expect("a plan must exist");
		assert!(plan.steps[0] == PlanStep::MoveTo { object: 0 });
		match &plan.steps[1] {
			PlanStep::Interact { object: 0, interaction: 0, estimated_duration } => {
				assert!((estimated_duration - (70.0 - 45.0) / 3.0).abs() < 0.01);
			}
			other => panic!("expected sleep step, got {other:?}"),
		}
	}

	#[test]
	fn chained_plan_satisfies_precondition() {
		// Fulfillment is the goal, but Work needs Energy >= 60 and we have 45:
		// the planner must chain Sleep -> Work.
		let goal = Goal {
			need: "Fulfillment".into(),
			condition: Condition::at_least("Fulfillment", 70.0),
			urgency: 0.6,
			critical: false,
		};
		let plan = find_plan(&start_state(45.0, 30.0), &test_actions(), &goal, &limits(), &needs(), 3.0);

		let plan = plan.expect("a chained plan must exist");
		let names: Vec<String> = plan
			.steps
			.iter()
			.map(|s| s.describe(&["Rest".into(), "Work".into()]))
			.collect();
		// Intermediate Sleep is costed at its max_time (the planner cannot know
		// the unlock point up front); execution ends it early once Work's Energy
		// precondition holds.
		assert_eq!(
			names,
			vec![
				"MoveTo Rest".to_string(),
				"Interact Rest#0 ~60.0s".to_string(),
				"MoveTo Work".to_string(),
				"Interact Work#0 ~40.0s".to_string()
			]
		);
	}

	#[test]
	fn no_plan_when_unreachable() {
		let goal = Goal {
			need: "Fulfillment".into(),
			condition: Condition::at_least("Fulfillment", 100.0),
			urgency: 0.6,
			critical: false,
		};
		let plan = find_plan(&start_state(45.0, 30.0), &test_actions(), &goal, &limits(), &needs(), 3.0);
		// Work can push Fulfillment only to 30 + 45s * 1.0 = 75 < 100.
		assert!(plan.is_none());
	}

	#[test]
	fn already_satisfied_goal_returns_none() {
		let goal = Goal {
			need: "Energy".into(),
			condition: Condition::at_least("Energy", 70.0),
			urgency: 0.0,
			critical: false,
		};
		let plan = find_plan(&start_state(85.0, 70.0), &test_actions(), &goal, &limits(), &needs(), 3.0);
		assert!(plan.is_none());
	}
}
