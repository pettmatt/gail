// use lazy_static::lazy_static;
use std::collections::HashMap;
use std::sync::Mutex;

// Removed for now. Checking if using managers would be cleaner.
// lazy_static! {
//     static ref GLOBAL_BLACKBOARD: Mutex<HashMap<String, i32>> = Mutex::new(HashMap::new());
// 	static ref GLOBAL_AI_INSTANCE: Mutex<HashMap<String, Box<dyn AIInstance>>> = HashMap::new(); // AI brain and agent
// }

pub trait AIInstance {
	type AgentNode;
	fn new(&self, agent: Self::AgentNode, ai_instance: GailAIInstance) -> Self;
}

#[derive(Default, Debug)]
pub struct AIManager<I: AIInstance> {
	hashes: Vec<String>, // Keep for now. Remove if not useful.
	global_blackboard: Mutex<HashMap<String, String>>,
	global_ai_instances: Mutex<HashMap<String, Box<I>>>
}

impl<I: AIInstance> AIManager<I> {
	fn new(&self) -> Self {
		let hashes = Vec::new();
		let global_blackboard: Mutex<HashMap<String, String>> = Mutex::new(HashMap::new());
		let global_ai_instances: Mutex<HashMap<String, Box<I>>> = Mutex::new(HashMap::new());

		AIManager {
			hashes,
			global_blackboard,
			global_ai_instances
		}
	}

	fn new_instance<T>(&mut self, instance: I, agent: I::AgentNode, ai: GailAIInstance) -> String {
		let hash_length = {
			let instances = self.global_ai_instances.lock().unwrap();
			instances.len()
		};
		let hash = format!("ai_instance_{}", hash_length);
		let instance = instance.new(agent, ai);

		let mut instance = self.global_ai_instances.lock().unwrap();
		// Only insert if the key doesn't exist
		instance.entry(hash.clone()).or_insert(agent);

		// To keep track what hashes we have (can be removed later)
		self.hashes.push(hash.clone());

		hash
	}

	fn get_instance(&self, hash: &String) -> &Box<I> {
		let instance = self.global_ai_instances.lock().unwrap();
		instance.get(hash).unwrap()
	}
}

pub struct GailAIInstance {
	brain: String,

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