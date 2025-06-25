use godot::prelude::*;
use godot::classes::Node3D;
use crate::base::convertor::godot_convertor;

// World struct holds the necessary data about the world that the npcs can interact with.

#[derive(GodotClass, PartialEq, Debug, Default)]
#[class(init, internal)]
pub struct World {
	shape: i64,
	range: [f64; 2],
	nodes: godot_convertor::to_gail::WorldData
}

impl World {
	pub fn new(shape: i64, range: [f64; 2], world_node: &Node3D) -> Self {
		let nodes = godot_convertor::to_gail::initialize_world_data(world_node);

		Self {
			shape,
			range,
			nodes
		}
	}
}