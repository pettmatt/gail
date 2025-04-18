use godot::prelude::*;

struct Gail;

#[derive(GodotClass)]
#[class(init, internal)]
struct World {
	shape: i64,
	range: [f64; 2]
}

#[godot_api]
impl World {
	fn init() -> Self {
        godot_print!("Hello, world! Says Gail.");

        Self {
            shape: 300,
			range: [2.2, 4.0]
        }
    }
}

#[gdextension]
unsafe impl ExtensionLibrary for Gail {

}