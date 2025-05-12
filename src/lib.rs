#![allow(unused)]
use godot::classes::CharacterBody3D;
use godot::prelude::*;
use serde::Deserialize;

mod utility;
mod base {
	pub mod character;
	mod world;
}

const GAIL_AGENT_GROUP: &str = "gail_agent_group";

#[derive(GodotClass, Debug)]
#[class(init, tool, base=Node3D)]
struct Gail {
	base: Base<Node3D>,
	#[export]
	character_node: Option<Gd<CharacterBody3D>>,
	#[export]
	character_amount: i32,
	previous_amount: i32,
	// Pointers to created Nodes
	character_instances: Vec<Gd<Node>>,
	// Controls
	#[export]
	run_ai: bool,
	#[export]
	ai_initialized: bool
}

#[godot_api]
impl Gail {
	#[func]
	fn retrieve_gail_agent_nodes(&mut self) {
		let nodes: Array<Gd<Node>> = self.base().get_tree().unwrap().get_nodes_in_group(GAIL_AGENT_GROUP);
	}
}

#[godot_api]
impl INode3D for Gail {
	// fn init(base: Base<Node3D>) -> Self {
	// 	Self {}
	// }

	fn process(&mut self, _delta: f64) {
		// Create agents
		if self.previous_amount != self.character_amount {
			godot_print!("Gail::PropertyChanged: {:?}", self);
			self.previous_amount = self.character_amount;

			// 1) Create hash store for Characters after character JSON is set
			let file_path = "JSON/npc/unique/characters.json";
			if let Some(json_data) = utility::json::read_json_file_godot(file_path) {
				godot_print!("Gail::characters: {:?}", json_data);
				let mut count = 0;

				// Spawn correct amount of nodes
				for character in 0..self.character_amount {
					if let Some(mut node) = self.get_character_node().clone() {
						// Remove parent, so it can be "reparented" to Gail node.
						// Shouldn't affect the original instance of the node.
						if let Some(mut parent) = node.get_parent() {
							parent.remove_child(&node);
						}

						// Add to a group to make it easy to retrieve later
						node.add_to_group(GAIL_AGENT_GROUP);

						// node.set_name();
						self.base_mut().add_child(&node);

						let owner = self.base().clone().upcast::<Node>();
						node.set_owner(&owner);

						// For some reason the agents are not showing in the scene tree

						for child in self
							.base()
							.find_children_ex(&GString::from("*"))
							.recursive(false)
							.done()
							.iter_shared()
						{
							godot_print!("Child: {}", child.to_string());
							self.character_instances.push(child);
						}

						count = count + 1
					}
				}

				self.ai_initialized = false;
				godot_print!("Gail created {} characters", count);
			} else {
				godot_print!("Gail couldn't parse JSON file: {}", file_path);
			}
		}

		// Initialize Gail library (AI manager), so each agent instance can execute run()
		if !self.ai_initialized {
			// Create AI manager singleton

			// Create instances based on agent count

			self.ai_initialized = true;
		}

		// Trigger the AI for each agent
		if self.run_ai {
			
		}

		// Later on:
		// - use JSON-values to create unique agent instances
	}
}

#[gdextension]
unsafe impl ExtensionLibrary for Gail {}

#[cfg(test)]
mod tests {
	use super::*;
	// use crate::base::Base;

	#[test]
	fn gail_exposed_correctly() {
		// let result = Base;
		// assert_eq!(result, Base);
	}
}