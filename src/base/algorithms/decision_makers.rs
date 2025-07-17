pub mod goap_ida_another_impl {
	use std::collections::HashMap;
	use std::hash::{Hash, Hasher};
	use std::collections::hash_map::DefaultHasher;

	trait Action {
		fn is_valid<F: FnOnce(&i32)>(&self, state: &HashMap<&str, &i32>, property: &str, condition: F) -> bool;
		fn get_cost(&self, state: &HashMap<&str, &i32>, property: &str) -> i32;
		// fn clone_action(&self) -> Box<dyn Action>;
	}

	trait Goal {
		// When goal is fulfilled the owner could update its own value.
		fn new(desired_state: &'static HashMap<&'static str, &'static i32>) -> Self;
		fn is_fulfilled(&self) -> bool;
		fn get_priority(&self) -> i32;
	}

	trait Planner {
		fn find_best_plan<G: Goal, A: Action>(
			state: &HashMap<&str, &i32>,
			actions: Vec<A>,
			goal: G
		) -> HashMap<&'static str, &'static i32>; // Collection of actions
		fn find_possible_plans<G: Goal, A: Action>(
			state: &HashMap<&str, &i32>,
			actions: Vec<A>,
			goal: G
		) -> Vec<A>; // Possible path to achieve goal
		fn can_create_plan_with_action<A: Action>(
			plan: &HashMap<&str, &i32>,
			action: A
		) -> bool;
		fn create_plan_with_action<A: Action>(
			plan: &HashMap<&str, &i32>,
			action: A
		) -> &'static HashMap<&'static str, &'static i32>;
		fn is_possible_plan(
			plan: &HashMap<&str, &i32>,
			state: &HashMap<&str, &i32>
		) -> &'static HashMap<&'static str, &'static i32>;
	}

	// trait Heuristic {
	// 	fn estimate<W: WorldState>(&self, world_state: &W) -> f32;
	// }

	#[derive(Clone)]
	struct GenericAction;
	impl Action for GenericAction {
		fn is_valid<F>(&self, state: &HashMap<&str, &i32>, property: &str, condition: F) -> bool
		where F: FnOnce(&i32) {
			if let Some(value) = state.get(property) {
				condition(&value)
			}

			false
		}

		fn get_cost(&self, state: &HashMap<&str, &i32>, property: &str) -> i32 {
			if let Some(cost) = state.get(property) {
				return **cost
			}

			-1
		}
	}

	#[derive(Clone)]
	struct GenericGoal<'a> {
		desired_state: &'a HashMap<&'a str, &'a i32>
	}

	impl<'a> Goal for GenericGoal<'a> {
		fn new(desired_state: &static HashMap<&static str, &static i32>) -> Self {
			GenericGoal { desired_state }
		}

		fn is_fulfilled(&self) -> bool {
			!self.desired_state.is_empty()
		}

		fn get_priority(&self) -> i32 {
			if let Some(priority) = self.desired_state.get("priority") {
				return **priority
			}

			0
		}
	}

}
