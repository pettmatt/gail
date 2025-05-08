#![allow(unused)]
use godot::prelude::*;
use serde::Deserialize;

mod utility;
mod base {
	pub mod character;
	mod world;
}

#[derive(GodotClass, Debug)]
#[class(init, base=Node3D)]
struct Gail {
	// base: Base<Node3D>,
	#[export]
	character_amount: i32,
}

#[godot_api]
impl Gail {
	// fn new(_owner: &Node) -> Self {}
	#[func]
	fn property_changed(&self) {
		godot_print!("Gail::PropertyChanged: {:?}", self);
	}
}

fn placeholder_on_change() {
	// 1) Create hash store for Characters after character JSON is set.
	let file_path = "../../JSON/npc/unique/characters.json";
	if let Some(json_data) = utility::json::read_json_file(file_path) {
		godot_print!("Gail::characters: {:?}", json_data);
	} else {
		godot_print!("Gail couldn't parse JSON file: {}", file_path);
	}

	// 2) Iterate through the characters to create Godot character nodes (base is passed through Gail node).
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