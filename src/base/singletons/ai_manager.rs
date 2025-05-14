// use lazy_static::lazy_static;
use std::collections::HashMap;
use std::sync::Mutex;

use godot::global::print;

use crate::GodotAIInstance;

// Removed for now. Checking if using managers would be cleaner.
// lazy_static! {
//     static ref GLOBAL_BLACKBOARD: Mutex<HashMap<String, i32>> = Mutex::new(HashMap::new());
// 	static ref GLOBAL_AI_INSTANCE: Mutex<HashMap<String, Box<dyn AIInstance>>> = HashMap::new(); // AI brain and agent
// }

pub trait AIInstance {
	type AgentNode;
	fn new(agent: Self::AgentNode, gail_ai_instance: Option<GailAIInstance>) -> Self;
	fn set_gail_ai_instance(&mut self, gail_intance: GailAIInstance);
	fn set_agent_decision(&mut self);
	fn run() {
		print!("Test run");
	}
}

#[derive(Default, Debug)]
pub struct AIManager<I: AIInstance> {
	hashes: Vec<String>, // Keep for now. Remove if not useful.
	global_blackboard: Mutex<HashMap<String, String>>,
	global_ai_instances: Mutex<HashMap<String, Box<I>>>,
	run_algorithm: Option<i32>
}

impl<I: AIInstance> AIManager<I> {
	pub fn new() -> Self {
		let hashes: Vec<String> = Vec::new();
		let global_blackboard: Mutex<HashMap<String, String>> = Mutex::new(HashMap::new());
		let global_ai_instances: Mutex<HashMap<String, Box<I>>> = Mutex::new(HashMap::new());
		let run_algorithm = None;

		AIManager {
			hashes,
			global_blackboard,
			global_ai_instances,
			run_algorithm
		}
	}

	pub fn new_instance(&mut self, ai_instance: I) -> String { // gail_instance: GailAIInstance
		let hash_length = {
			let instances = self.global_ai_instances.lock().unwrap();
			instances.len()
		};
		let hash = format!("ai_instance_{}", hash_length);

		let mut instance_guard = self.global_ai_instances.lock().unwrap();
		// Only insert if the key doesn't exist
		instance_guard.entry(hash.clone()).or_insert(Box::new(ai_instance));

		// To keep track what hashes we have (can be removed later)
		self.hashes.push(hash.clone());

		hash
	}

	pub fn get_instance(&self, hash: &String) -> &Box<I> {
		let instance = self.global_ai_instances.lock().unwrap();
		instance.get(hash).unwrap()
	}

	pub fn set_alogrithm(&mut self) {

	}

	pub fn run(&self) {
		if Some(self.run_algorithm) == None {
			panic!("Before executing Run() set run_algorithm property.")
		}

		let ai_decisions = {
			let mut guard = self.global_ai_instances.lock().unwrap();
			for (key, value) in guard.iter_mut() {
				let output = 0; // Just a placeholder for now
				value.set_agent_decision();
			}
		};
	}
}

pub struct GailAIInstance {
	brain: Mutex<HashMap<String, String>>,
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