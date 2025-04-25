struct Consideration;

impl Consideration {
	// Load the configuration.
	fn initialize() -> bool;

	// Called once per decision cycle, allows the consideration to 
	// evaluate the situation and determine what to return.
	fn calculate();

	// These are GAIA's weight values. They return the
	// results computed by Calculate().
	fn get_addend() -> float;
	fn get_multiplier() -> float;
	fn get_rank() -> float;

	// Certain considerations need to know if/when they are selected or deselected.
	fn select();
	fn deselect();
}