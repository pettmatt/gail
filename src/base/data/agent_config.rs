use serde::Deserialize;

/// Parsed contents of `json/characters/agent.json`, runtime tuning shared by
/// every NPC driven by the Gail node.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct AgentConfig {
	pub movement: MovementConfig,
	pub planner: PlannerSettings,
	pub wander: WanderSettings,
}

impl Default for AgentConfig {
	fn default() -> Self {
		AgentConfig {
			movement: MovementConfig::default(),
			planner: PlannerSettings::default(),
			wander: WanderSettings::default(),
		}
	}
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(default)]
pub struct MovementConfig {
	/// Walk speed in meters per second.
	pub speed: f32,
	/// Downward acceleration while airborne (m/s^2).
	pub gravity: f32,
}

impl Default for MovementConfig {
	fn default() -> Self {
		MovementConfig { speed: 3.0, gravity: 9.8 }
	}
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(default)]
pub struct PlannerSettings {
	/// Maximum number of steps in a plan.
	pub max_depth: usize,
	/// Search safety valve.
	pub max_expansions: usize,
	/// Seconds between soft "is there a better goal now?" checks.
	pub replan_interval: f32,
	/// How much more urgent another goal must be to steal the current one.
	pub urgency_margin: f32,
}

impl Default for PlannerSettings {
	fn default() -> Self {
		PlannerSettings {
			max_depth: 5,
			max_expansions: 400,
			replan_interval: 6.0,
			urgency_margin: 0.15,
		}
	}
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(default)]
pub struct WanderSettings {
	/// Max distance of a wander target from the current position.
	pub radius: f32,
	/// Seconds to wait between pointless wander trips.
	pub cooldown: f32,
	/// Give up on a wander target after this many seconds.
	pub timeout: f32,
}

impl Default for WanderSettings {
	fn default() -> Self {
		WanderSettings { radius: 10.0, cooldown: 6.0, timeout: 15.0 }
	}
}
