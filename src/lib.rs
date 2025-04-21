#![allow(unused)]
use godot::prelude::*;

pub mod base;

struct Gail;

#[gdextension]
unsafe impl ExtensionLibrary for Gail {}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::base::Base;

	#[test]
	fn gail_exposed_correctly() {
		// let result = Base;
		// assert_eq!(result, Base);
	}
}