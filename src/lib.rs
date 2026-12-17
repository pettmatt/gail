#![allow(unused)]
use base::agent::{Agent, TickContext};
use base::data::agent_config::AgentConfig;
use base::data::interactions::InteractionsFile;
use base::data::needs::NeedsConfig;
use base::smart_objects::scan_world;
use godot::classes::Node3D;
use godot::prelude::*;
use std::collections::HashSet;

mod utility;
mod inspector;
mod gd_utility;
mod base {
	mod convertor;
	pub mod agent;
	pub mod data;
	pub mod goap;
	pub mod smart_objects;
}

const DEFAULT_NEEDS_JSON: &str = "res://gail/json/characters/stats/needs.json";
const DEFAULT_INTERACTIONS_JSON: &str = "res://gail/json/objects/interactions.json";
const DEFAULT_AGENT_JSON: &str = "res://gail/json/characters/agent.json";

/// Everything loaded from JSON plus the scanned world, kept alive between
/// frames. Built once in `ready()`.
struct Runtime {
	config: AgentConfig,
	needs_config: NeedsConfig,
	objects: Vec<base::smart_objects::SmartObject>,
	object_keys: Vec<String>,
	agents: Vec<Agent>,
	inverted: HashSet<String>,
	need_keys: HashSet<String>,
}

/// Gail is the bridge between the game and the AI library: point it at the
/// world node, give it the JSON configuration files and it drives every
/// CharacterBody3D child as a goal-planning NPC.
#[derive(GodotClass)]
#[class(init, base=Node3D)]
struct Gail {
	base: Base<Node3D>,
	/// Node that contains the NPCs and the usable objects.
	#[export]
	game_world: NodePath,
	#[export(file)]
	needs_file: GString,
	#[export(file)]
	interactions_file: GString,
	#[export(file)]
	agent_config_file: GString,
	/// Master switch for the AI update loop.
	#[export]
	run_ai: bool,
	/// Print goal selection, plans and plan events to the console.
	#[export]
	debug_logs: bool,
	runtime: Option<Runtime>,
}

#[godot_api]
impl INode3D for Gail {
	fn ready(&mut self) {
		self.runtime = None;

		let needs_path = or_default(&self.needs_file, DEFAULT_NEEDS_JSON);
		let interactions_path = or_default(&self.interactions_file, DEFAULT_INTERACTIONS_JSON);
		let agent_path = or_default(&self.agent_config_file, DEFAULT_AGENT_JSON);

		let needs_config: NeedsConfig = match utility::json::read_json(&needs_path) {
			Ok(config) => config,
			Err(error) => {
				godot_error!("[Gail] couldn't load needs from {}: {}", needs_path, error);
				return;
			}
		};
		let interactions: InteractionsFile = match utility::json::read_json(&interactions_path) {
			Ok(config) => config,
			Err(error) => {
				godot_error!("[Gail] couldn't load interactions from {}: {}", interactions_path, error);
				return;
			}
		};
		let config: AgentConfig = match utility::json::read_json(&agent_path) {
			Ok(config) => config,
			Err(error) => {
				godot_error!("[Gail] couldn't load agent config from {}: {}", agent_path, error);
				return;
			}
		};

		let Some(world) = self
			.base()
			.get_node_or_null(&self.game_world)
			.and_then(|node| node.try_cast::<Node3D>().ok())
		else {
			godot_error!(
				"[Gail] game_world node not found (path: '{}'): set it in the inspector.",
				self.game_world.to_string()
			);
			return;
		};

		let scan = scan_world(&world, &interactions);
		if scan.npcs.is_empty() {
			godot_error!("[Gail] no CharacterBody3D children found under the game world. Nothing to drive.");
			return;
		}

		let inverted: HashSet<String> = needs_config.inverted.iter().cloned().collect();
		let need_keys: HashSet<String> = needs_config.needs.iter().cloned().collect();
		let object_keys: Vec<String> = scan.objects.iter().map(|o| o.name.clone()).collect();
		let agents: Vec<Agent> = scan
			.npcs
			.iter()
			.map(|npc| Agent::new(npc.clone(), &needs_config))
			.collect();

		godot_print!(
			"[Gail] ready: {} agents, {} smart objects ({}), needs: [{}]",
			agents.len(),
			scan.objects.len(),
			object_keys.join(", "),
			needs_config.needs.join(", ")
		);

		self.runtime = Some(Runtime {
			config,
			needs_config,
			objects: scan.objects,
			object_keys,
			agents,
			inverted,
			need_keys,
		});
	}

	fn process(&mut self, delta: f64) {
		let Some(runtime) = self.runtime.as_mut() else { return };
		if !self.run_ai {
			return;
		}
		let dt = delta as f32;

		let ctx = TickContext {
			objects: &runtime.objects,
			object_keys: runtime.object_keys.clone(),
			config: &runtime.config,
			needs_config: &runtime.needs_config,
			inverted: &runtime.inverted,
			need_keys: &runtime.need_keys,
			debug: self.debug_logs,
		};

		for agent in runtime.agents.iter_mut() {
			agent.tick(dt, &ctx);
		}
	}
}

/// Uses the inspector value if set, otherwise a built-in default path.
fn or_default(value: &GString, default: &str) -> String {
	let text = String::from(value);
	if text.trim().is_empty() {
		default.to_string()
	} else {
		text
	}
}

#[gdextension]
unsafe impl ExtensionLibrary for Gail {}
