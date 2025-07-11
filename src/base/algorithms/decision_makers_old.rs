pub mod goap_ida {
	// Alogrithm mimics the IDA* algorithm that was introduced in "Artificial Intelligence for games" book
	use std::collections::HashMap;
	use std::fmt::Debug;
	use std::hash::{Hash, Hasher};
	use std::collections::hash_map::DefaultHasher;
	use godot::builtin::Callable;
	use godot::global::godot_print;

	trait WorldModel: Clone + Eq + Hash {
		fn next_action(&self) -> Option<Box<dyn Action>>;
		fn apply_action<A: Action + ?Sized>(&mut self, action: &A);
	}

	trait Goal {
		fn is_fulfilled<W: WorldModel>(&self, world_model: &W) -> bool;
	}

	trait Heuristic {
		fn estimate<W: WorldModel>(&self, world_model: &W) -> f32;
	}

	trait Action {
		fn get_cost(&self) -> f32;
		fn clone_action(&self) -> Box<dyn Action>;
	}

	struct TranspositionTableEntry<W: WorldModel> {
		world_model: Option<W>,
		depth: usize,
	}

	impl<W: WorldModel> TranspositionTableEntry<W> {
		fn new() -> Self {
			TranspositionTableEntry {
				world_model: None,
				depth: usize::MAX,
			}
		}
	}

	struct TranspositionTable<W: WorldModel> {
		entries: Vec<TranspositionTableEntry<W>>,
		size: usize,
	}

	impl<W: WorldModel> TranspositionTable<W> {
		fn new(size: usize) -> Self {
			let mut entries = Vec::with_capacity(size);
			for _ in 0..size {
				entries.push(TranspositionTableEntry::new());
			}

			TranspositionTable { entries, size }
		}

		fn has(&self, world_model: &W) -> bool {
			godot_print!("Transposition table :: has");
			let mut hasher = DefaultHasher::new();
			world_model.hash(&mut hasher);
			let hash_value = hasher.finish() as usize;
			let entry = &self.entries[hash_value % self.size];
			entry.world_model.as_ref() == Some(world_model)
		}

		fn add(&mut self, world_model: W, depth: usize) {
			godot_print!("Transpositoin table :: add");
			let mut hasher = DefaultHasher::new();
			world_model.hash(&mut hasher);
			let hash_value = hasher.finish() as usize;
			let entry = &mut self.entries[hash_value % self.size];

			if entry.world_model.as_ref() == Some(&world_model) {
				if depth < entry.depth {
					entry.depth = depth;
				}
			} else {
				if depth < entry.depth {
					entry.world_model = Some(world_model);
					entry.depth = depth;
				}
			}
		}
	}

	fn plan_action<W, G, H>(world_model: W, goal: G, heuristic: H, max_depth: usize) -> Option<Box<dyn Action>>
	where
		W: WorldModel,
		G: Goal,
		H: Heuristic,
	{
		let mut cutoff = heuristic.estimate(&world_model);
		let mut transposition_table: TranspositionTable<W> = TranspositionTable::new(1000); // Arbitrary size

		godot_print!("Plan action :: started");
		godot_print!("cutoff :: {}", cutoff);
		godot_print!("transposition_table :: {:?}", transposition_table.size);

		while cutoff >= 0.0 {
			let (new_cutoff, action) = do_depth_first(
				world_model.clone(),
				&goal,
				&heuristic,
				&mut transposition_table,
				max_depth,
				cutoff,
			);

			cutoff = new_cutoff;

			if let Some(action) = action {
				return Some(action);
			}
		}

		godot_print!("Plan action :: ended");
		None
	}

	fn do_depth_first<W, G, H>(
		world_model: W,
		goal: &G,
		heuristic: &H,
		transposition_table: &mut TranspositionTable<W>,
		max_depth: usize,
		cutoff: f32,
	) -> (f32, Option<Box<dyn Action>>)
	where
		W: WorldModel,
		G: Goal,
		H: Heuristic,
	{
		let mut search_for_plan = true;
		let mut costs: Vec<f32> = Vec::with_capacity(max_depth);
		let mut models: Vec<W> = Vec::with_capacity(max_depth + 1);
		let mut actions: Vec<Box<dyn Action>> = Vec::with_capacity(max_depth);

		models.push(world_model);
		let mut current_depth: usize = 0;
		let mut smallest_cutoff: f32 = f32::INFINITY;

		while search_for_plan {
			if goal.is_fulfilled(&models[current_depth]) {
				let action = actions.get(0);

				if let Some(action) = action {
					return (cutoff, Some(action.clone_action()));
				}
			}

			// Check if we're at max depth
			if current_depth >= max_depth {
				// I would rather use isize rather than usize,
				// but because it's less supported we need to do use an if-statement.
				if current_depth == 0 {
					search_for_plan = false;
				} else {
					current_depth -= 1;
				}
				continue;
			}

			let mut cost: f32 = heuristic.estimate(&models[current_depth]);

			if !costs.is_empty() {
				cost = cost + costs[current_depth];
			}

			// Check if we need to prune based on the cost
			if cost > cutoff {
				if cost < smallest_cutoff {
					smallest_cutoff = cost;
				}

				if current_depth == 0 {
					search_for_plan = false;
				} else {
					current_depth -= 1;
				}
				continue;
			}

			// Try next action
			if let Some(next_action) = models[current_depth].next_action() {
				models.push(models[current_depth].clone());
				actions.push(next_action);
				let action = &*actions[current_depth];
				models[current_depth + 1].apply_action(action);
				costs.push(costs[current_depth] + actions[current_depth].get_cost());

				if !transposition_table.has(&models[current_depth + 1]) {
					transposition_table.add(
						models[current_depth + 1].clone(),
						current_depth + 1
					);
					current_depth += 1;
				}
			} else {
				if current_depth == 0 {
					search_for_plan = false;
				} else {
					current_depth -= 1;
				}
			}
		}

		(smallest_cutoff, None)
	}

	#[derive(Clone, Eq, PartialEq, Hash)]
	struct MockWorldModel;
	impl WorldModel for MockWorldModel {
		fn next_action(&self) -> Option<Box<dyn Action>> {
			None
		}

		fn apply_action<A: Action + ?Sized>(&mut self, _action: &A) {
			// Apply action logic here
		}
	}

	struct MockGoal;
	impl Goal for MockGoal {
		fn is_fulfilled<W: WorldModel>(&self, _world_model: &W) -> bool {
			true
		}
	}

	struct MockHeuristic;
	impl Heuristic for MockHeuristic {
		fn estimate<W: WorldModel>(&self, _world_model: &W) -> f32 {
			0.0
		}
	}

	#[derive(Clone)]
	struct ActionItem {
		name: String,
		action: Callable,
		condition: Vec<Callable>,
		costs: Vec<Callable>,
		priority: i32,
	}

	impl Action for ActionItem {
		fn get_cost(&self) -> f32 { 0.0 }

		fn clone_action(&self) -> Box<dyn Action> {
			Box::new(self.clone())
		}
	}

	pub fn test() {
		let world_model = MockWorldModel;
		let heuristic = MockHeuristic;
		let max_depth = 10;
		let goal = MockGoal;

		let action = plan_action(world_model, goal, heuristic, max_depth);
		godot_print!("Test is done")
	}
}