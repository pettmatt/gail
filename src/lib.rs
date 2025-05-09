#![allow(unused)]
use godot::prelude::*;
use serde::Deserialize;

mod utility;
mod base {
	pub mod character;
	mod world;
}

#[derive(GodotClass, Debug)]
#[class(init, tool, base=Node3D)]
struct Gail {
	base: Base<Node3D>,
	#[export]
	character_node: Option<Gd<Node3D>>,
	#[export]
	character_amount: i32,
	previous_amount: i32,
}

#[godot_api]
impl Gail {}

#[godot_api]
impl INode3D for Gail {
	// fn init(base: Base<Node3D>) -> Self {
	// 	Self {}
	// }

	fn process(&mut self, delta: f64) {
		if self.previous_amount != self.character_amount {
			godot_print!("Gail::PropertyChanged::New: {:?}", self);
			self.previous_amount = self.character_amount;

			// 1) Create hash store for Characters after character JSON is set.
			let file_path = "JSON/npc/unique/characters.json";
			if let Some(json_data) = utility::json::read_json_file(file_path) {
				godot_print!("Gail::characters: {:?}", json_data);
				// Spawn correct amount of game objects
				// let node = self.get_character_node().unwrap();
				// self.base_mut().add_child(&node);
			} else {
				godot_print!("Gail couldn't parse JSON file: {}", file_path);
			}
		}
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