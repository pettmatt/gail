// use lazy_static::lazy_static;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::fmt;

use crate::base::algorithms::models::humanoid::HumanoidDefault;
use crate::base::algorithms::models::Models as ModelKind;
use crate::base::algorithms::models::Model as AIModel;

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
	global_blackboard: Arc<Mutex<HashMap<String, String>>>,
	pub ai_instances: Arc<Mutex<HashMap<String, Box<I>>>>,
	_marker: std::marker::PhantomData<M> // Makes sure M doesn't create an error
}

impl<I, M> AIManager<I, M>
where I: AIInstance<M>, M: AIModel {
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
			let instances = self.ai_instances.lock().unwrap();
			instances.len()
		};
		let hash: String = format!("ai_instance_{}", hash_length);

		let mut instance_guard = self.ai_instances.lock().unwrap();
		// Only insert if the key doesn't exist
		instance_guard.entry(hash.clone()).or_insert(Box::new(ai_instance));

		// To keep track what hashes we have (can be removed later)
		self.hashes.push(hash.clone());

		hash
	}

	pub fn get_hashes(&self) -> &Vec<String> {
		&self.hashes
	}

	pub fn run(&self) {
		let mut instance_guard = self.ai_instances.lock().unwrap();

		for (key, instance) in instance_guard.iter_mut() {
			instance.as_mut().next_agent_decision();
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