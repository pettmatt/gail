pub mod json {
	use godot::classes::{file_access, FileAccess, Json, ResourceLoader};
	use godot::prelude::*;
	use serde::de::DeserializeOwned;
	use serde_json::{Result, Value};
	use std::fs::File;
	use std::io::Read;

	// Tools to process JSON
	pub fn read_json_file_os<T: for<'de> serde::Deserialize<'de>>(file_path: &str) -> Result<T> {
		let mut file = File::open(file_path).unwrap();
		let mut data = String::new();
		file.read_to_string(&mut data).unwrap();
		// TODO: Check the difference between "?" and unwrap().
	
		let result: T = serde_json::from_str(&data).unwrap();
		Ok(result)
	}

	pub fn read_json_file_godot(file_path: &str) -> Option<Variant> {
		// Note: The file path starts from the root of the Godot project.
		// Load the JSON file as a resource.
		// let json_resource: Option<Gd<Resource>> = ResourceLoader::singleton().load(file_path);

		// // Check if the resource was loaded successfully
		// if let Some(resource) = json_resource {
		// 	// Parse the resource as JSON
		// 	let json = resource.cast::<Json>();
		// 	// Parse the JSON data into a Variant
		// 	let json_data: Variant = json.to_variant();
		// 	return Some(json_data);
		// }

		// None
		assert!(FileAccess::file_exists(file_path));
		let file = FileAccess::open(file_path, file_access::ModeFlags::READ)?;
		let json = file.get_as_text();
		let mut json_object = Json::new_gd();
		json_object.parse(&json);
		Some(json_object.get_data())
	}
	

	pub mod validate {
		// Tools to validate data from JSON.
		// If JSON handles numbers, we can limit the maximum and minimum 
		// by including max and min properties and these functions make sure
		// those properties are honored.
		trait ValueObject {
			fn get_value(&self) -> i32;
		}

		struct MinMaxObject {
			value: i32,
			max: i32,
			min: i32
		}

		impl ValueObject for MinMaxObject {
			fn get_value(&self) -> i32 {
				if self.min < self.value {
					self.min
				} else if self.value > self.max {
					self.max
				} else {
					self.value
				}
			}
		}

		fn get_value(object: &impl ValueObject) {
			object.get_value();
		}

		struct MaxObject {
			value: i32,
			max: i32
		}

		impl ValueObject for MaxObject {
			fn get_value(&self) -> i32 {
				if self.value > self.max {
					self.max
				} else {
					self.value
				}
			}
		}

		struct MinObject {
			value: i32,
			min: i32
		}

		impl ValueObject for MinObject {
			fn get_value(&self) -> i32 {
				if self.value < self.min {
					self.min
				} else {
					self.value
				}
			}
		}
	}
}

// REMOVE if custom vector solution is not needed
pub mod vectors {
	pub struct Vector3 {
		x: i32,
		y: i32,
		z: i32
	}
}