// Base of the Gail library.
use godot::prelude::*;
use character::Character;
use world::World;

mod character;
mod world;

#[derive(GodotClass, PartialEq, Debug)]
#[class(no_init, internal)]
pub struct Base {
	world: World,
	character: Character
}

#[godot_api]
impl Base {}