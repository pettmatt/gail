use std::rc::Rc;
use rand::Rng;
use godot::prelude::*;

#[derive(Default, PartialEq, Debug)]
pub struct Name {
	first_name: String,
	last_name: String,
}

pub struct Range {
	starting_corner: Vector3,
	ending_corner: Vector3
}

impl Range {
	fn calculate_area(&self) -> f32 {
		self.ending_corner.x * self.starting_corner.z
	}
}

// impl<T, const N: usize> Range<T, N> {
// 	fn new(inner: Vec<T>) -> Result<Self, Vec<T>> {
// 		if inner.len() <= N {
// 			Ok(Range { inner })
// 		} else {
// 			Err(inner)
// 		}
// 	}
// }

#[derive(GodotClass, PartialEq, Debug)]
#[class(init, internal)]
pub struct Character {
	id: i64,
	name: Name,
	race: String,
	skills: Vec<Rc<i32>>,
	motives: Vec<i32>,
	position: Rc<Vector3>, // Should one entity hold all of the positions?
	hometown: Rc<Vector3>
}

// Reminder: https://doc.rust-lang.org/book/ch10-01-syntax.html#in-method-definitions
// #[godot_api]
impl Character {
	pub fn new(
		id: i64,
		name: Name,
		race: String,
		skills: Vec<i32>,
		motives: Vec<i32>,
		position: Vector3,
		hometown: Vector3
	) -> Self {
		let p_skills: Vec<Rc<i32>> =
			skills.into_iter().map(Rc::new).collect();
		Character {
			id,
			name,
			race,
			skills: p_skills,
			motives,
			position: Rc::new(position),
			hometown: Rc::new(hometown),
		}
	}

	pub fn move_random(range: Range, y_axis: f32) -> Vector3 {
		// Generates random vector3 positions within a certain range.
		let (max_height, min_width) = (range.starting_corner.z, range.starting_corner.x);
		let (min_height, max_width) = (range.ending_corner.z, range.ending_corner.x);

		let mut rng = rand::rng();
		let z = rng.random_range(min_height..max_height);
		let x = rng.random_range(min_width..max_width);

		Vector3::new(x, y_axis, z)
	}

	pub fn move_to_goal(goal: Vector3) -> Vec<Vector3> {
		// Used to create short distance Path3D object that guides the NPC to their goal.
		// Short distance is easier to generate and can be tweaked easily if the AI brain sees fit.
		vec![Vector3::new(0.0, 0.0, 0.0)]
	}

	pub fn move_flee() {}
	pub fn move_arrive() {}
}