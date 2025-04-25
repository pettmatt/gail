struct AIBlackboardGlobal {}

impl AIBlackboardGlobal {
	fn new(placeholder_value: i32) -> Self {
		AIBlackboardGlobal { placeholder_value }
	}

	fn value() -> Self {
		Self
	}
}