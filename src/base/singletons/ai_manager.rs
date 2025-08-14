// use lazy_static::lazy_static;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::fmt::{self, Debug};

use godot::prelude::{Node};
use godot::classes::{CharacterBody3D, Node3D};
use godot::global::godot_print;
use godot::obj::{Gd, GodotClass, Inherits};

use crate::base::algorithms::models::humanoid::HumanoidDefault;
use crate::base::algorithms::models::Models as ModelKind;
use crate::base::algorithms::models::Model as AIModel;
use crate::base::convertor::godot_convertor;
use crate::GAIL_AGENT_GROUP;

// Removed for now. Checking if using managers would be cleaner.
// lazy_static! {
//     static ref GLOBAL_BLACKBOARD: Mutex<HashMap<String, i32>> = Mutex::new(HashMap::new());
// 	static ref GLOBAL_AI_INSTANCE: Mutex<HashMap<String, Box<dyn AIInstance>>> = HashMap::new(); // AI brain and agent
// }

pub trait AIInstance<M: AIModel>
where M: Clone {
	type AgentNode;
	fn new(agent: Self::AgentNode, gail_ai_instance: Option<GailAIInstance<M>>) -> Self;
	fn set_gail_ai_instance(&mut self, gail_instance: GailAIInstance<M>);
	fn next_agent_decision(&mut self);
	fn remove_agent(&mut self, parent: &mut Node3D);
}

#[derive(Debug, Default, Clone)]
pub struct AIManager<I, M: AIModel>
where I: AIInstance<M>, M: Clone  {
	hashes: Vec<u32>, // Keep for now. Remove if not useful.
	pub global_blackboard: Arc<Mutex<HashMap<String, String>>>,
	pub ai_instances: Arc<Mutex<HashMap<u32, Box<I>>>>,
	_marker: std::marker::PhantomData<M>, // Makes sure M doesn't create an error
}

impl<I, M> AIManager<I, M>
where
	I: AIInstance<M> + Debug + Clone,
	M: AIModel + Clone
{
	pub fn new() -> Self {
		let hashes: Vec<u32> = Vec::new();
		let global_blackboard: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(HashMap::new()));
		let ai_instances: Arc<Mutex<HashMap<u32, Box<I>>>> = Arc::new(Mutex::new(HashMap::new()));

		AIManager {
			hashes,
			global_blackboard,
			ai_instances,
			_marker: std::marker::PhantomData
		}
	}

	pub fn new_instance(&mut self, agent: I) { // gail_instance: GailAIInstance
		godot_print!("Adding new instance to manager");
		let hash: u32 = {
			let lock = self.ai_instances.lock();
			if let Ok(instances) = lock {
				instances.len() as u32
			} else {
				0
			}
		};
		godot_print!("Hash {}", hash);

		let mut lock = self.ai_instances.lock();
		if let Ok(mut guard) = lock {
			// Only insert if the key doesn't exist
			guard.entry(hash.clone()).or_insert(Box::new(agent));
			let t = guard.get(&hash);
			godot_print!("we got the lock, agent should exist in hashmap: {:?}", t);
		}

		// To keep track what hashes we have (can be removed later)
		self.hashes.push(hash);
	}

	pub fn get_instance(&mut self, hash: &u32) -> Option<Box<I>> {
		let lock = self.ai_instances.lock();
		let guard = match lock {
			Ok(guard) => guard,
			Err(poisoned) => poisoned.into_inner(),
		};

		guard.get(hash).map(|boxed| (*boxed).clone())
	}

	pub fn modify_instance(&mut self, hash: &u32, new_value: Box<I>) -> Option<Box<I>> {
		let lock = self.ai_instances.lock();
		let mut guard = match lock {
			Ok(guard) => guard,
			Err(poisoned) => poisoned.into_inner(),
		};

		let mut result: Option<Box<I>> = None;

		if let std::collections::hash_map::Entry::Occupied(mut entry) = guard.entry(*hash) {
			result = Some(new_value.clone());
			*entry.get_mut() = new_value;
		}

		result
	}

	pub fn remove_instance(&mut self, hash: &u32, parent: &mut Node3D) {
		let lock = self.ai_instances.lock();
		let mut guard = match lock {
			Ok(guard) => guard,
			Err(poisoned) => poisoned.into_inner(),
		};

		let key_value_option = guard.get_mut(&hash);
		if let Some(instance) = key_value_option {
			instance.remove_agent(parent);
			guard.remove(hash);
			godot_print!("Removed instance ({})", hash);
		} else {
			godot_print!("Couldn't remove an instance ({})", hash);
		}
	}

	// Might not be needed, do more testing
	// fn initialize(&mut self, scene_root: &Node3D) {}

	pub fn get_hashes(&self) -> &Vec<u32> {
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

impl<M> Clone for GailAIInstance<M>
where M: AIModel + Clone {
	fn clone(&self) -> Self {
		let lock = self.brain.lock();
		let guard = match lock {
			Ok(guard) => guard,
			Err(poisoned) => poisoned.into_inner(),
		};

		let brain: HashMap<String, String> = guard.clone();
		let ai_model: Option<M> = self.ai_model.clone();

		Self {
			brain: Mutex::new(brain),
			ai_model
		}
	}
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