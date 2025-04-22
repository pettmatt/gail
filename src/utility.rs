mod utility {
	mod json {
		use serde::de::DeserializeOwned;
		use serde_json::{Result, Value};
		use std::fs::File;
		use std::io::Read;

		// Tools to process JSON
		fn read_json_from_file<T: DeserializeOwned>(file_path: &str) -> Result<T> {
			let mut file = File::open(file_path)?;
			let mut contents = String::new();
			file.read_to_string(&mut contents)?;
		
			let data: T = serde_json::from_str(&contents)?;
			Ok(data)
		}

		mod validate {
			// Tools to validate data from JSON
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

			trait ValueObject {
				fn get_value(&self) -> i32;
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

			struct MinMaxObject {
				value: i32,
				max: i32,
				min: i32
			}
		}
	}
}