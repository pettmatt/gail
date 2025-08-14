#![allow(unused)]
use base::algorithms::decision_makers_old;
use base::algorithms::models::Model as AIModel;
use base::algorithms::models::humanoid::HumanoidDefault;
use base::character::Character;
use gd_utility::node_tree;
use godot::{classes::CharacterBody3D, classes::SceneTree, obj::NewAlloc};
use godot::prelude::*;
use serde::Deserialize;
use base::singletons::ai_manager::{AIInstance, AIManager, GailAIInstance};
use std::fmt;

mod utility;
mod inspector;
mod gd_utility;
mod base {
	pub mod character;
	mod world;
	mod convertor;
	pub mod singletons {
		pub mod ai_manager;
	}
	pub mod algorithms {
		pub mod models;
		pub mod decision_makers;
		pub mod decision_makers_old;
	}
}

const GAIL_AGENT_GROUP: &str = "gail_agent_group";

#[derive(Debug, Default)]
struct AiInitialization {
	base_init_done: bool,
	update_needed: bool
}

#[derive(GodotClass, Debug)]
#[class(init, tool, base=Node3D)]
struct Gail {
	base: Base<Node3D>,
	#[export]
	game_world: Option<Gd<Node3D>>,
	game_world_processed: (bool, i64), // If processed and world ID
	#[export(file)]
	asset_file: GString,
	#[export]
	character_amount: u32,
	previous_amount: u32,
	// Controls
	#[export]
	run_ai: bool,
	ai_initialized: AiInitialization,
	ai_manager: AIManager<GodotAIInstance<CharacterBody3D>, HumanoidDefault>,

	npc_list: Vec<Gd<CharacterBody3D>>,

	// JSON files
	#[export(file)]
	character_init_file: GString,

	// Add dropdown menu for model enums.
}

#[godot_api]
impl Gail {
	#[func]
	fn retrieve_gail_agent_nodes(&mut self) -> Array<Gd<Node>> {
		self.base().get_tree().unwrap().get_nodes_in_group(GAIL_AGENT_GROUP)
	}

	// fn find_agent_node_by_name(&mut self, name: String) -> Option<Gd<Node>> {
	// 	let node = self.agent_nodes.iter().find_map(|node| {
	// 		let node_name = node.get(&StringName::from("name")).to_string();
	// 		if node_name == name {
	// 			Some(node.clone())
	// 		} else {
	// 			None
	// 		}
	// 	});

	// 	node
	// }
}

#[godot_api]
impl INode3D for Gail {
	fn enter_tree(&mut self) {}
	fn exit_tree(&mut self) {}

	fn ready(&mut self) {
		godot_print!("================================");
		godot_print!("SELF {:?}", self);
		godot_print!("MANAGER {:?}", self.ai_manager);
		godot_print!("================================");
		// Todo: Initialize the values correctly (manager).
		// Manager initialized correctly and agents added correctly.
		// Check how removing was handled, currently the already existing instances
		// cannot be removed, and the inspector adds a new instance even if it should remove 1.

		self.ai_manager = AIManager::new();

		godot_print!("Here 1");
		if let Some(parent) = &self.game_world {
			godot_print!("Here 2, in if");
			for child in parent
			.find_children_ex(&GString::from("*"))
			.recursive(false)
			.done()
			.iter_shared()
			{
				godot_print!("Here 3, in loop");
				if let Ok(node) = child.try_cast::<CharacterBody3D>() {
					godot_print!("Here 4, can be cast into character body 3D");
					self.npc_list.push(node.clone());
					let agent = GodotAIInstance::new(node, None);
					self.ai_manager.new_instance(agent);
					godot_print!("AI manager state {:?}", self.ai_manager.ai_instances);
				}
			}
		}


		self.character_amount = self.npc_list.len() as u32;
		self.previous_amount = {
			let lock = self.ai_manager.ai_instances.lock();
			let guard = match lock {
				Ok(guard) => guard,
				Err(poisoned) => poisoned.into_inner()
			};
			guard.len() as u32
		};

		if self.npc_list.len() > 0 {
			let mut guard = self.ai_manager.ai_instances.lock().unwrap();
			let mut keys_to_remove: Vec<u32> = Vec::new();

			keys_to_remove.extend(
				guard.iter()
					.filter(|(_, instance)| {
						self.npc_list.iter()
							.all(|npc| instance.agent.get_name() != npc.get_name())
					})
					.map(|(key, _)| key.clone())
			);

			for name in keys_to_remove.iter() {
				guard.remove(name);
			}
		}

		self.game_world_processed = (false, 0);
		self.ai_initialized = AiInitialization {
			base_init_done: false,
			update_needed: false
		};

		let t = &self.ai_manager.ai_instances.lock().unwrap();
		godot_print!("================================");
		godot_print!("SELF {:?}", self);
		godot_print!("MANAGER {:?}", self.ai_manager);
		godot_print!("INSTANCES {:?}", t);
		godot_print!("================================");
	}

	// Todo: when nodes are removed, they are removed in incorrect order.
	fn process(&mut self, _delta: f64) {
		// Initialize Gail library (AI manager), so each agent instance can execute run()
		if !self.ai_initialized.base_init_done {
			// Create AI manager "singleton"
			godot_print!("Manager, which should exists {:?}", &self.ai_manager);

			// Currently sets the model for each instance. Instances are created on ready stage.
			// Should probably move to its own function which is triggered on ready and here (for new instances).
			for hash in self.ai_manager.get_hashes() {
				let lock = self.ai_manager.ai_instances.lock();
				let mut guard = match lock {
					Ok(guard) => guard,
					Err(poisoned) => poisoned.into_inner(),
				};

				if let Some(instance) = guard.get_mut(hash) {
					if let Some(ai_instance) = instance.gail_ai_instance.as_mut() {
						ai_instance.set_model(HumanoidDefault);
					}
				}
			}

			self.ai_initialized.base_init_done = true;
		}

		if self.previous_amount != self.character_amount {
			self.ai_initialized.update_needed = true;
		}

		// Create agents
		if self.ai_initialized.update_needed {
			godot_print!("Gail::PropertyChanged: {:?}", self);
			self.previous_amount = self.character_amount;

			// 1) Create hash store for Characters after character JSON is set
			let file_path: &str = &String::from(&self.character_init_file);
			if let Some(json_data) = utility::json::read_json_file_godot(file_path) {
				// godot_print!("Gail::characters: {:?}", json_data);

				let new_ai_instance_count: i32 = {
					let lock = self.ai_manager.ai_instances.lock();
					let guard = match lock {
						Ok(guard) => guard,
						Err(poisoned) => {
							godot_print_rich!("[color=orange][b]Mutex was poisoned[/b][/color]");
							poisoned.into_inner()
						}
					};
					
					godot_print_rich!("[color=blue]calculation check:[/color] {} ::: {:?}", &self.character_amount, &self.ai_manager);
					self.character_amount as i32 - guard.len() as i32
				};

				godot_print!("new ai instsance count {}", new_ai_instance_count);

				for index in 0..new_ai_instance_count.abs() {
					// Removing nodes if there count is less than node amount
					if new_ai_instance_count < 0 {
						godot_print_rich!("[b]Removing AI instances[/b]");

						let key: Option<u32> = {
							// Lock the Mutex and immediately drop the Result and Guard after cloning the key
							let lock = self.ai_manager.ai_instances.lock();
							let guard = match lock {
								Ok(guard) => guard,
								Err(poisoned) => {
									poisoned.into_inner()
								}
							};
							godot_print!("manager before removing a child {}: {:?}", guard.len(), guard);
							guard.keys().next().cloned()
						};

						if let Some(key) = key {
							if let Some(parent) = self.game_world.as_mut() {
								self.ai_manager.remove_instance(&key, parent);
								godot_print!("Removed {}", &key);
							} else {
								godot_error!("Cannot remove AI instance without game world node.");
							}
						}

						continue;
					}
					
					// Spawn correct amount of nodes
					godot_print!("Creating: {}, {}", new_ai_instance_count, new_ai_instance_count < 0);
					let parent = self.game_world.as_mut().unwrap();
					let node_name: Option<&str> = None;

					if let Some(name) = node_name {
						let node_exists = self.npc_list.iter().any(|child|
							child.get_name() == StringName::from(name)
						);

						if node_exists {
							// To prevent creating duplicate nodes
							continue;
						}
					}

					let mut npc_node = gd_utility::node_tree::load_node::<CharacterBody3D>(
						parent.clone(),
						&String::from(&self.asset_file), // To be changed to: json_data.model_file_path
					);

					if let Some(mut node) = npc_node {
						let godot_group = Some(GAIL_AGENT_GROUP);

						// Position doesn't really matter right now and
						// by default the position is center of a scene.
						// node.set_position(Vector3::new(0.0, 0.0, 0.0));

						if let Some(group) = godot_group {
							node.add_to_group(group);
						}
						if let Some(name) = node_name {
							node.set_name(name);
						} else {
							let sub_name = format!("node_{}", index + 1);
							node.set_name(&sub_name);
						}

						node.set_owner(&parent.clone());

						if let Ok(n) = node.clone().try_cast::<CharacterBody3D>() {
							self.npc_list.push(n);
						}

						let agent = GodotAIInstance::new(node, None);
						self.ai_manager.new_instance(agent);
					}
				}

				self.ai_initialized.update_needed = false;
			} else {
				godot_print!("Gail couldn't parse JSON file: {}", file_path);
			}
		}

		// Trigger the AI for each agent.
		// For some reason, doesn't trigger every frame, but only when the agent count is changed.
		if self.run_ai {
			godot_print!("Running");
			self.ai_manager.run();
		}

		check_if_game_world_changed(&mut self.game_world_processed, &self.game_world);

		// Later on:
		// - use JSON-values to create unique agent instances
	}
}

fn check_if_game_world_changed(current_state: &mut (bool, i64), current_world: &Option<Gd<Node3D>>) {
	let current_world_id = match current_world {
		Some(ref_value) => ref_value.get("id").clone().hash(),
		_ => -1
	};

	// World has not been passed to Gail or something weird happened
	if current_world_id == -1 {
		godot_print!("Gail::GameWorldChangedCheck: World has not been passed to Gail or something weird happened.");
		return;
	}

	// By default the current state has a unique number of 0, which indicates that initial processing needs to be done.
	let initialization_required: bool = current_state.1 == 0;
	let world_changed: bool = current_state.1 != current_world_id;

	if initialization_required || world_changed {
		// 1) Convert and minimize the world data.
		// GodotConvertor.ToGail.World()

		// 2) Generate new unique string value. If Godot includes unique id for each node, which is updated if they change, we can just use it, so we don't need to generate it.
		current_state.1 = current_world_id;
	}
}

#[derive(Debug)]
struct BaseStats {} // Add function that creates random stats based on if the character is unique or based on the race and job.

#[derive(Debug)]
struct AgentBlackboard {
	base_stats: BaseStats,
	goals: Array<i32>, // Possible goals are listed in a table, with their requirements (reach lvl x, aquire title y).
}

#[derive(Debug)]
pub struct GodotAIInstance<T: GodotClass + Inherits<Node>> {
	// blackboard: AgentBlackboard,
	pub agent: Gd<T>, // Pointer to Godot agent
	pub gail_ai_instance: Option<GailAIInstance<HumanoidDefault>>
}

impl AIInstance<HumanoidDefault> for GodotAIInstance<CharacterBody3D> {
	type AgentNode = Gd<CharacterBody3D>;

	fn new(agent: Self::AgentNode, gail_ai_instance: Option<GailAIInstance<HumanoidDefault>>) -> Self {
		GodotAIInstance { agent, gail_ai_instance }
	}

	fn set_gail_ai_instance(&mut self, gail_instance: GailAIInstance<HumanoidDefault>) {
		self.gail_ai_instance = Some(gail_instance);
	}

	fn next_agent_decision(&mut self) {
		godot_print!("Next agent decision triggered");
		// Activate decision maker logic for the agent.
		// Get current state and
		// Get desired goal state from agent
		// Pass them to decision maker
		// Make a plan
		// When plan is made and is verified to be the best, execute it
		decision_makers_old::goap_ida::test()
	}

	fn remove_agent(&mut self, parent: &mut Node3D) {
		parent.remove_child(&self.agent);
	}
}

impl Default for GodotAIInstance<CharacterBody3D> {
	fn default() -> Self {
		Self {
			agent: CharacterBody3D::new_alloc(),
			gail_ai_instance: None
		}
	}
}

impl Clone for GodotAIInstance<CharacterBody3D> {
	fn clone(&self) -> Self {
		let agent: Gd<CharacterBody3D> = self.agent.clone();
		let gail_ai_instance = self.gail_ai_instance.clone();

		Self {
			agent,
			gail_ai_instance
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	// use crate::base::Base;

	#[test]
	fn gail_json_parsing() {
		let file_path = "JSON/npc/unique/characters.json";
		if let Some(json_data) = utility::json::read_json_file_godot(file_path) {
			assert_eq!(json_data, Variant::nil());
		}
	}
}

#[gdextension]
unsafe impl ExtensionLibrary for Gail {}
