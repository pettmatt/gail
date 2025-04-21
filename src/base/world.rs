use godot::prelude::*;

// World struct holds the necessary data about the world that the npcs can interact with.

#[derive(GodotClass, PartialEq, Debug)]
#[class(no_init, internal)]
pub struct World {
	shape: i64,
	range: [f64; 2]
}

impl World {
	fn init() -> Self {

		Self {
			shape: 300,
			range: [2.2, 4.0]
		}
	}

	pub fn new() -> Self {
		Self {
			shape: 300,
			range: [2.2, 4.0]
		}
	}
}