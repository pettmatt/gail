// State machine could work with enums or with custom struct.
// Test which one is better / easier to maintain.
pub struct Transition {
	is_triggered: bool,
	target: &State
}

impl Transition {
	fn is_triggered(&self) -> bool {
		self.is_triggered
	}

	fn get_target_state(&self) -> &State {
		&self.target
	}

	fn get_action(&self) -> &None {
		&self.target.action
	}
}

pub struct State {
	action: None,
	entry_action: None,
	exit_action: None,
	transitions: Vec<Transition>
}

impl State {
	fn get_action(&self) -> None {
		self.action
	}

	fn get_entry_action(&self) -> None {
		self.entry_action
	}

	fn get_exit_action(&self) -> None {
		self.exit_action
	}

	fn get_transitions(&self) -> None {
		self.transitions
	}
}

pub struct StateMachine {
	states: Vec<>,
	initial_state: Enum,
	current_state: Result<Enum>,
}

impl StateMachine {
	fn new(&self, states: Vec<Enum>, initial_state: Enum) -> Self {
		StateMachine {
			states,
			initial_state,
			current_state: None
		}
	}

	fn update() {
		let transition_triggered = None;

		for transition in current_state {
			if transition.is_triggered() {
				transition_triggered = transition;
				break;
			}
		}

		if transition_triggered {
			let triggered_state = transition_triggered.get_target_state();

			let actions = current_state.get_exit_action();
			// include actions from triggered_state in actions.
			// include triggered_state's entry action.

			// Complete the transition and return the action list.
			current_state = triggered_state;
			actions
		} else {
			current_state.get_action()
		}
	}
}