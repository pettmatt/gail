pub mod goap_ida_another_impl {
	mod utility {
		pub fn number_into_bool(number: &i32) -> bool {
			if *number == 0 {
				return false;
			} else {
				return true;
			}
		}
	}

	use std::collections::HashMap;
	use std::hash::{Hash, Hasher};
	use std::collections::hash_map::DefaultHasher;
	use std::thread::current;

	trait Action {
		fn is_valid<F: FnOnce(&i32) -> bool>(&self, state: &HashMap<String, i32>, property: &String, condition: F) -> bool;
		fn get_cost(&self, state: &HashMap<String, i32>) -> i32;
		// fn clone_action(&self) -> Box<dyn Action>;
	}

	trait Goal {
		// When goal is fulfilled the owner could update its own value.
		fn is_fulfilled(&self) -> bool;
		fn get_priority(&self) -> i32;
	}

	trait Planner {
		fn find_best_plan<G: Goal>(
			&self,
			state: &HashMap<String, i32>,
			actions: &Vec<GenericAction>,
			goal: &GenericGoal
		) -> Option<HashMap<String, i32>>; // Collection of actions
		fn find_possible_plans<G: Goal>(
			&self,
			state: &HashMap<String, i32>,
			actions: &Vec<GenericAction>,
			goal: &GenericGoal
		) -> Vec<Plan>; // Possible path to achieve goal
		fn can_create_plan_with_action(
			&self,
			plan: &Plan,
			action: &GenericAction
		) -> bool;
		fn create_plan_with_action(
			&self,
			state: &HashMap<String, i32>,
			plan: &Plan,
			action: &GenericAction
		) -> Plan;
		fn is_possible_plan(
			&self,
			plan: &Plan,
			state: &HashMap<String, i32>
		) -> bool;
	}

	// Might not be useful later, need to make working version of the planner without this feature
	// trait Heuristic {
	// 	fn estimate<S: State>(&self, state: &S) -> f32;
	// }

	#[derive(Clone, PartialEq)]
	struct GenericAction {
		effects: HashMap<String, i32>,
		preconditions: HashMap<String, i32>
	}

	impl Action for GenericAction {
		fn is_valid<F: FnOnce(&i32) -> bool>(&self, state: &HashMap<String, i32>, property: &String, condition: F) -> bool {
			if let Some(value) = state.get(property) {
				return condition(&value);
			}

			false
		}

		fn get_cost(&self, state: &HashMap<String, i32>) -> i32 {
			if let Some(cost) = state.get(&"cost".to_string()) {
				return *cost
			}

			-1
		}
	}

	#[derive(Clone)]
	struct GenericGoal {
		pub desired_state: HashMap<String, i32>
	}

	impl<'a> Goal for GenericGoal {
		fn is_fulfilled(&self) -> bool {
			!self.desired_state.is_empty()
		}

		fn get_priority(&self) -> i32 {
			if let Some(priority) = self.desired_state.get("priority") {
				return *priority;
			}

			0
		}
	}

	#[derive(Clone)]
	struct Plan {
		cost: i32,
		actions: Vec<GenericAction>,
		desired_state: HashMap<String, i32>,
	}

	#[derive(Clone)]
	struct GenericPlanner;

	impl Planner for GenericPlanner {
		fn find_best_plan(
			&self,
			state: &HashMap<String, i32>,
			actions: &Vec<GenericAction>,
			goal: &GenericGoal
		) -> Option<Plan> {
			let plans: Vec<Plan> = self.find_possible_plans(&state, &actions, &goal);
			let mut best_plan: Option<Plan> = None;

			for plan in plans {
				let mut current_cost = -0;

				if let Some(ref best_plan) = best_plan {
					current_cost = best_plan.cost;
				}

				let new_cost_is_lower: bool = plan.cost < current_cost;
				if best_plan.is_none() || new_cost_is_lower {
					best_plan = Some(plan);
				}
			}

			best_plan
		}

		fn find_possible_plans(
			&self,
			state: &HashMap<String, i32>,
			actions: &Vec<GenericAction>,
			goal: &GenericGoal
		) -> Vec<Plan> {
			let mut planning_plans: Vec<Plan> = Vec::new();
			planning_plans.insert(planning_plans.len(), Plan {
				cost: 0,
				desired_state: goal.desired_state.clone(),
				actions: Vec::new()
			});
			let mut possible_plans = Vec::new();

			while !planning_plans.is_empty() {
				let last_plan = planning_plans.pop().unwrap();

				for action in actions {
					if last_plan.actions.contains(action) {
						continue;
					}

					let condition = |value: &i32| {
						if value > &-1 {
							return true;
						}

						false
					};

					if !action.is_valid(&state, &String::from("cost"), condition) {
						continue;
					}
					if !self.can_create_plan_with_action(&last_plan, &action) {
						continue;
					}

					let plan = self.create_plan_with_action(&state, &last_plan, &action);
					if self.is_possible_plan(&plan, &state) {
						possible_plans.insert(possible_plans.len(), plan);
					}
				}
			}

			possible_plans
		}

		fn can_create_plan_with_action(&self, plan: &Plan, action: &GenericAction) -> bool {
			for effect in action.effects {
				// I know this is going to be a little messy, but for now 
				// let's see how far we can get with using 0 as false and 1 as true.
				match utility::number_into_bool(&effect.1) {
					true => {
						if plan.desired_state != HashMap<(String, i32)>::from(effect) {
							return false;
						}
					},
					false => {
						if plan.desired_state == HashMap<(String, i32)>::from(effect) {
							return false;
						}
					}
				}
			}

			true
		}

		fn create_plan_with_action(
			&self,
			state: &HashMap<String, i32>,
			plan: &mut Plan,
			action: &GenericAction
		) -> Plan {
			let mut new_plan = Plan {
				cost: plan.cost + action.get_cost(&state),
				actions: vec![action.clone()],
				desired_state: HashMap::new()
			};
			new_plan.actions.append(&mut plan.actions);
			let mut desired_state = plan.desired_state.clone();

			for (key, effects) in &action.effects {
				let act_effects = action.effects.get(key).unwrap_or(&0);

				match utility::number_into_bool(&act_effects) {
					true => desired_state.remove(key),
					false => desired_state.insert(key.to_string(), 1)
				};
			}

			for (key, _) in action.preconditions.iter() {
				let precondition = action.preconditions.get(key).unwrap_or(&0);

				match utility::number_into_bool(precondition) {
					true => desired_state.insert(key.to_string(), 1),
					false => desired_state.remove(key)
				};
			}

			new_plan.desired_state = desired_state;
			new_plan
		}

		fn is_possible_plan(&self, plan: &Plan, state: &HashMap<String, i32>) -> bool {
			for (key, _) in &plan.desired_state {
				match utility::number_into_bool(&plan.desired_state.get(&key.to_string()).unwrap_or(&0)) {
					true => {
						if !state.contains_key(&key.to_string()) {
							return false;
						}
					},
					false => {
						if state.contains_key(&key.to_string()) {
							return false;
						}
					}
				}
			}

			true
		}
	}
}
