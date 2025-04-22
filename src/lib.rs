#![allow(unused)]
use godot::prelude::*;

mod utility;
mod base {
	mod character;
	mod world;
}

struct Gail;

#[gdextension]
unsafe impl ExtensionLibrary for Gail {}

#[cfg(test)]
mod tests {
	use super::*;
	// use crate::base::Base;

	#[test]
	fn gail_exposed_correctly() {
		// let result = Base;
		// assert_eq!(result, Base);
	}
}