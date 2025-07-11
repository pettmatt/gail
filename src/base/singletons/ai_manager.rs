// use lazy_static::lazy_static;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::fmt::{self, Debug};

use godot::classes::Node3D;
use godot::global::godot_print;

use crate::base::algorithms::models::humanoid::HumanoidDefault;
use crate::base::algorithms::models::Models as ModelKind;
use crate::base::algorithms::models::Model as AIModel;
use crate::GAIL_AGENT_GROUP;

// Removed for now. Checking if using managers would be cleaner.
// lazy_static! {
//     static ref GLOBAL_BLACKBOARD: Mutex<HashMap<String, i32>> = Mutex::new(HashMap::new());
// 	static ref GLOBAL_AI_INSTANCE: Mutex<HashMap<String, Box<dyn AIInstance>>> = HashMap::new(); // AI brain and agent
// }

pub trait AIInstance<M: AIModel> {
	type AgentNode;
	fn new(agent: Self::AgentNode, gail_ai_instance: Option<GailAIInstance<M>>) -> Self;
	fn set_gail_ai_instance(&mut self, gail_intance: GailAIInstance<M>);
	fn next_agent_decision(&mut self);
}

#[derive(Debug, Default)]
pub struct AIManager<I, M: AIModel>
where I: AIInstance<M>  {
	hashes: Vec<String>, // Keep for now. Remove if not useful.
	pub global_blackboard: Arc<Mutex<HashMap<String, String>>>,
	pub ai_instances: Arc<Mutex<HashMap<String, Box<I>>>>,
	_marker: std::marker::PhantomData<M> // Makes sure M doesn't create an error
}

impl<I, M> AIManager<I, M>
where
	I: AIInstance<M> + Debug,
	M: AIModel
{
	pub fn new() -> Self {
		let hashes: Vec<String> = Vec::new();
		let global_blackboard: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(HashMap::new()));
		let ai_instances: Arc<Mutex<HashMap<String, Box<I>>>> = Arc::new(Mutex::new(HashMap::new()));

		AIManager {
			hashes,
			global_blackboard,
			ai_instances,
			_marker: std::marker::PhantomData
		}
	}

	pub fn new_instance(&mut self, ai_instance: I) -> String { // gail_instance: GailAIInstance
		let hash_length: usize = {
			let lock = self.ai_instances.lock();
			if let Ok(instances) = lock {
				instances.len()
			} else {
				0
			}
		};
		let hash: String = format!("ai_instance_{}", hash_length);

		let mut lock = self.ai_instances.lock();
		if let Ok(mut guard) = lock {
			// Only insert if the key doesn't exist
			guard.entry(hash.clone()).or_insert(Box::new(ai_instance));
		}

		// To keep track what hashes we have (can be removed later)
		self.hashes.push(hash.clone());

		hash
	}

	// Might not be needed, do more testing
	fn initialize(&mut self, scene_root: &Node3D) {
		// let nodes = scene_root.get_children();

		// for node in nodes.iter_shared() {
		// 	let is_in_group = node.is_in_group(GAIL_AGENT_GROUP);

		// 	if is_in_group {
		// 		let existing_instances = Vec::new();
		// 		let guard_result = self.ai_instances.lock();

		// 		if let Ok(guard) = guard_result {
		// 			for (hash, boxed_instance) in guard.into_iter() {
		// 				if let Ok(i) = instance.downcast::<Box<dyn AIInstance<M> + Debug>>() {
							
		// 				}
		// 			}
		// 		}
		// 	}
		// }
	}

	pub fn get_hashes(&self) -> &Vec<String> {
		&self.hashes
	}

	pub fn run(&self) {
		godot_print!("Running");
		let mut lock = self.ai_instances.lock();

		if let Ok(mut instance_guard) = lock {
			for (key, instance) in instance_guard.iter_mut() {
				instance.as_mut().next_agent_decision();
				godot_print!("Loop {:?} :: {}", instance, key);
			}

			godot_print!("For loop ended :: {:?}", instance_guard);
		}

	}

	// pub fn get_instance(&self, hash: &String) -> Box<I> {
	// 	let instance = self.ai_instances.lock().unwrap();
	// 	instance.get(hash).cloned().expect("AI instance value")
	// }
}

pub struct GailAIInstance<M: AIModel> {
	brain: Mutex<HashMap<String, String>>,
	ai_model: Option<M>
}

impl<M: AIModel> fmt::Debug for GailAIInstance<M> {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "Debug: {:?}", self.brain)
	}
}

impl<M: AIModel> GailAIInstance<M> {
	fn new() -> Self {
		let ai_model = None;
		let brain = Mutex::new(HashMap::new());

		Self { ai_model, brain }
	}

	pub fn set_model(&mut self, model: M) {
		self.ai_model = Some(model);
	}

	pub fn run(&self) {
		let ai_actions = {
			if self.ai_model.is_none() {
				panic!("Before executing Run() set ai_model property for every instance.")
			}

			// let output = 0; // Just a placeholder for now
			// value.next_agent_decision();
		};
	}
}

struct AIGlobalManager {}

// Handles settings that originate from JSON/XML files (loading, parsing and storing).
struct AISpecificationManager {
	ai_specifications: String,
}

impl AISpecificationManager {
	fn init() {}
	fn get() {}
	// fn set() {}
}

// Handles logging.
struct AIOutputManager {}

// When ever the library needs to handle time, it should be handled through the ime manager.
// Example: cooldowns, max duration.
struct AITimeManager;
impl AITimeManager {
	fn get_time() -> std::time::SystemTime {
		// This is quick solution for now.
		// Later on this should be replaced to use in-game time.
		use std::time::SystemTime;
		SystemTime::now()
	}
}

struct AIRandomManager;
impl AIRandomManager {}