use super::state::WorldState;

/// Comparison used by preconditions, goals and stop conditions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareOp {
	AtLeast,
	AtMost,
}

impl CompareOp {
	pub fn from_str(value: &str) -> Option<Self> {
		match value {
			"at_least" | "greater_or_equal" | "ge" => Some(CompareOp::AtLeast),
			"at_most" | "less_or_equal" | "le" => Some(CompareOp::AtMost),
			_ => None,
		}
	}

	pub fn label(&self) -> &'static str {
		match self {
			CompareOp::AtLeast => ">=",
			CompareOp::AtMost => "<=",
		}
	}
}

/// "property OP value" assertion over a WorldState, `Energy >= 70`.
#[derive(Debug, Clone)]
pub struct Condition {
	pub property: String,
	pub op: CompareOp,
	pub value: f32,
}

impl Condition {
	pub fn at_least(property: &str, value: f32) -> Self {
		Condition {
			property: property.to_string(),
			op: CompareOp::AtLeast,
			value,
		}
	}

	pub fn at_most(property: &str, value: f32) -> Self {
		Condition {
			property: property.to_string(),
			op: CompareOp::AtMost,
			value,
		}
	}

	pub fn is_satisfied(&self, state: &WorldState) -> bool {
		match self.op {
			CompareOp::AtLeast => state.get(&self.property) >= self.value,
			CompareOp::AtMost => state.get(&self.property) <= self.value,
		}
	}

	pub fn describe(&self) -> String {
		format!("{} {} {:.0}", self.property, self.op.label(), self.value)
	}
}
