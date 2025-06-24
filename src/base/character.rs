use std::rc::Rc;
use godot::prelude::*;

#[derive(Default, PartialEq, Debug)]
pub struct Name {
	first_name: String,
	last_name: String,
	title: String
}

pub struct Range {
	starting_corner: Vector3,
	ending_corner: Vector3
}

#[derive(GodotClass, PartialEq, Debug)]
#[class(init, internal)]
pub struct Character {
	id: i64,
	name: Name,
	race: String,
	skills: Vec<Rc<i32>>,
	motives: Vec<i32>,
	position: Rc<Vector3>, // Should one entity hold all of the positions?
	hometown: Rc<Vector3> // Should important palce be referenced as a vector 3 or a string? In both cases the other value is fetched from a hash map.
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
		// Todo: Add minimum range, so the NPCs don't walk 0.1 meters.
		use rand::Rng;
		let (max_height, min_width) = (range.starting_corner.z, range.starting_corner.x);
		let (min_height, max_width) = (range.ending_corner.z, range.ending_corner.x);

		let mut rng = rand::rng();
		let z = rng.random_range(min_height..max_height);
		let x = rng.random_range(min_width..max_width);

		Vector3::new(x, y_axis, z) // Check distance between current position before returning.
	}

	pub fn move_to_goal(&self, goal: Vector3, smoothness: i32) -> Vec<Vector3> {
		// Used to create short distance Path3D object that guides the NPC to their goal.
		// Short distance is easier to generate and can be tweaked easily if the AI brain sees fit.

		// Should analize the world and where the NPC could walk. But for now let's generate x amount of Vectors that are used to generate Path3D in the engine itself.
		let direction: Vector3 = self.position.direction_to(goal);
		let route_points: Vec<_> = (1..7).collect();
		let step_length = 5.0 * smoothness as f32;

		let vectors: Vec<Vector3> = route_points.iter().map(|&value| {
			direction + Vector3::new(step_length, 0.0, step_length)
		}).collect();

		// Handling NPC locations:
		// The agent could call to the "AI system" that tracks NPC locations every time the agent reaches a given vector position.
		// After reaching the position the AI system could update the NPC position and if needed modify other paths.

		// Dynamically setting how many points agent is given on move_to_goal() call:
		// The function could handle setting the route point amount by checking how many NPCs there are.
		// With this the system gets information faster in densily populated areas, which could help NPC path finding.
		// Or maybe it's better to give agent the power to tweak the course. Will it be too heavy with 100s of NPCs?

		vectors
	}

	pub fn flee() {}
	pub fn move_to_position() {}
}