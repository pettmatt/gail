use std::rc::Rc;
use godot::prelude::*;

#[derive(Default, PartialEq, Debug)]
struct Name {
	first_name: String,
	last_name: String,
}

// #[derive(GodotClass)]
// #[class(init, internal)]
#[derive(PartialEq, Debug)]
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
	fn move_random(range: Vec<Vector3>) {}
	fn move_to_goal(goal: Vector3) {}
	fn move_flee() {}
	fn move_arrive() {}
}