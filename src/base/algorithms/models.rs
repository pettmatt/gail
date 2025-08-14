// use crate::base::algorithms::decision_makers;

// Models implement algorithms for a specific use case.
// For example humanoid and racer as the name may imply,
// implements the algorithms for humanoid movement and for driving.

pub enum Models {
	Humanoid
}

pub trait Model {}

pub mod humanoid {
	use crate::base::algorithms::models::Model;
	use crate::Vector3;

	trait Humanoid {
		fn move_here(target: Vector3, speed: i32) -> Vector3;
	}

	#[derive(Debug, Default, Clone)]
	pub struct HumanoidDefault;

	impl Humanoid for HumanoidDefault {
		fn move_here(target: Vector3, speed: i32) -> Vector3 {
			Vector3::new(0.0, 0.0, 0.0)
		}
	}

	impl Model for HumanoidDefault {}
}