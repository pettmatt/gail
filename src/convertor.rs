// Convertor contains all the necessary logic to convert 
// engine objects to useable within the Gail library.

pub mod GodotConvertor {
	mod FromGail {}
	mod ToGail {
    	use godot::classes::Node3D;

		struct World;

		fn minimize_data_world(world_node: &Node3D) -> World {
			World
		}
	}
}