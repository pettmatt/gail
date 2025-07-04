pub mod goap_ida_another_impl {
	use std::collections::HashMap;
	use std::hash::{Hash, Hasher};
	use std::collections::hash_map::DefaultHasher;

	trait WorldState {}

	trait Goal {
		// When goal is fulfilled the owner could update its own value.
		fn is_fulfilled<W: WorldState>(&self, world_state: &W) -> bool;
	}

	trait Heuristic {
		fn estimate<W: WorldState>(&self, world_state: &W) -> f32;
	}

	trait Action {
		fn is_valid(&self) -> f32;
		fn clone_action(&self) -> Box<dyn Action>;
	}

	#[derive(Clone)]
	struct AgentAction;
	impl Action for AgentAction {
		fn is_valid(&self) -> f32 { 0.0 }
		fn clone_action(&self) -> Box<dyn Action> { Box::new(self.clone())}
	}

	// struct ObjectAction {
	// 	action: Funtion,
	// 	condition: Object
	// }
}
