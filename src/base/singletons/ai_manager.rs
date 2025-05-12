use lazy_static::lazy_static;
use std::sync::Mutex;

lazy_static! {
    static ref GLOBAL_BLACKBOARD: Mutex<Vec<u8>> = Mutex::new(AIBlackboardGlobal::new());
	static ref GLOBAL_AI_INSTANCE: Mutex<HashMap<String, AIInstance>> = HashMap::new(); // AI brain and agent
}

// Move to lib.rs and use a trait to implement necessary functionalities, so the integration can be done in lib.rs
struct AIInstance {
	agent: String, // Pointer to Godot agent
	ai_instance: String // Pointer to Gail instance that contains the brain
}

impl AIInstance {
	fn new(&self, agent: String, ai_instance: String) -> Self {
		Self {
			agent,
			ai_instance
		}
	}
}

struct AIManager {
	hash_instance: Vec<String>
}

impl AIManager {
	fn new(&self) -> Self {
		let hash_instance = Vec::new();

		Self {
			hash_instance
		}
	}

	fn new_instance(&self) -> String {
		let hash = format!("ai_instance_{}", GLOBAL_AI_INSTANCE.len());
		let instance = AIInstance.new();
		GLOBAL_AI_INSTANCE.insert(&hash);
		hash
	}

	fn get_instance(&self, hash: &String) -> Option<AIInstance> {
		GLOBAL_AI_INSTANCE.get(&hash).unwrap()
	}
}

struct AIGlobalManager {}

// Handles settings that originate from JSON/XML files (loading, parsing and storing).
struct AISpecificationManager {
	ai_specifications: None,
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
	fn get_time() -> SystemTime {
		// This is quick solution for now.
		// Later on this should be replaced to use in-game time.
		use std::time::SystemTime;
		SystemTime::now();
	}
}

struct AIRandomManager;
impl AIRandomManager {}