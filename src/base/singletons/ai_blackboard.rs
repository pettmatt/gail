use lazy_static::lazy_static;
use std::sync::Mutex;

lazy_static! {
    static ref GLOBAL_BLACKBOARD: Mutex<Vec<u8>> = Mutex::new(AIBlackboardGlobal::new());
}

struct AIBlackboardGlobal {
	world: None,
	characters: None
}

impl AIBlackboardGlobal {
	fn new() -> Self {
		AIBlackboardGlobal {}
	}
	fn edit() {}
	fn add() {}
	fn get_value() -> Self {
		Self
	}
}