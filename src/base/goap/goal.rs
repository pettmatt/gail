use super::condition::Condition;
use super::state::WorldState;
use crate::base::data::needs::NeedsConfig;
use std::collections::HashSet;

/// A goal generated from a need, motive style: the planner must make
/// `condition` true in the world state. `urgency` (0..1) ranks goals against
/// each other and decides which one the NPC pursues. Critical goals (a need
/// beyond its critical threshold) always outrank merely urgent ones.
#[derive(Debug, Clone)]
pub struct Goal {
	pub need: String,
	pub condition: Condition,
	pub urgency: f32,
	pub critical: bool,
}

impl Goal {
	pub fn describe(&self) -> String {
		format!(
			"{} (urgency {:.2}{})",
			self.condition.describe(),
			self.urgency,
			if self.critical { ", CRITICAL" } else { "" }
		)
	}

	/// A weaker version of the goal used as fallback when no full plan exists:
	/// "improve the need by 10 points" instead of "reach the threshold".
	pub fn relaxed(&self, current: &WorldState) -> Goal {
		let value = current.get(&self.condition.property);
		let target = match self.condition.op {
			super::condition::CompareOp::AtLeast => self.condition.value.min(value + 10.0),
			super::condition::CompareOp::AtMost => self.condition.value.max(value - 10.0),
		};
		Goal {
			need: self.need.clone(),
			condition: Condition {
				property: self.condition.property.clone(),
				op: self.condition.op,
				value: target.max(0.0).min(100.0),
			},
			urgency: self.urgency,
			critical: self.critical,
		}
	}
}

/// Generates one goal per need that is currently on the wrong side of its goal
/// threshold. Critical goals (need beyond the critical threshold) are ranked
/// before all merely urgent ones; within each group, most urgent first.
/// Inverted needs (Stress) invert both the threshold checks and the
/// condition direction.
pub fn generate_goals(needs: &WorldState, config: &NeedsConfig, inverted: &HashSet<String>) -> Vec<Goal> {
	let mut goals: Vec<Goal> = Vec::new();

	for need in &config.needs {
		let value = needs.get(need);
		let is_inverted = inverted.contains(need);
		let critical = is_critical(need, value, config, inverted);

		if is_inverted {
			if value > config.thresholds.inverted_goal {
				let span = (100.0 - config.thresholds.inverted_goal).max(0.001);
				let urgency = (value - config.thresholds.inverted_goal) / span;
				goals.push(Goal {
					need: need.clone(),
					condition: Condition::at_most(need, config.thresholds.inverted_goal),
							 urgency,
							 critical,
					});
			}
		} else if value < config.thresholds.goal {
			let urgency = (config.thresholds.goal - value) / config.thresholds.goal.max(0.001);
			goals.push(Goal {
				need: need.clone(),
				condition: Condition::at_least(need, config.thresholds.goal),
				urgency,
				critical,
			});
		}
	}

	goals.sort_by(|a, b| {
		b.critical
			.cmp(&a.critical)
			.then(b.urgency.partial_cmp(&a.urgency).unwrap_or(std::cmp::Ordering::Equal))
	});
	goals
}

/// True when a need is on the wrong side of its critical threshold and should
/// hard-interrupt whatever the NPC is currently doing.
pub fn is_critical(need: &str, value: f32, config: &NeedsConfig, inverted: &HashSet<String>) -> bool {
	if inverted.contains(need) {
		value >= config.thresholds.inverted_critical
	} else {
		value <= config.thresholds.critical
	}
}
