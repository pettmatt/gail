use lazy_static::lazy_static;
use std::sync::Mutex;

lazy_static! {
    static ref GLOBAL_BLACKBOARD: Mutex<Vec<u8>> = Mutex::new(AIBlackboardGlobal::new());
}

struct AIManager {}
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