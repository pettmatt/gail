use godot::prelude::*;

// World struct holds the necessary data about the world that the npcs can interact with.

#[derive(GodotClass, PartialEq, Debug)]
#[class(init, internal)]
pub struct World {
	shape: i64,
	range: [f64; 2]
}

impl World {
	pub fn new(shape: i64, range: [f64; 2]) -> Self {
		Self {
			shape,
			range
		}
	}
}