use crate::base::algorithms::decision_makers;

// Models implement algorithms for a specific use case.
// For example humanoid and racer as the name may imply,
// implements the algorithms for humanoid movement and for driving.

pub mod models {
	pub mod humanoid {
		use crate::Vector3;

		fn move_here(target: Vector3, speed: i32) -> Vector3 { Vector3::new(0.0, 0.0, 0.0) }
	}
}