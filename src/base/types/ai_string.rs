// Strings are useful, but they also take up an unreasonable amount of space and are slow to compare.
// Because the library follows more or less GAIA's solutions we're going to use the djb2 hash function.
use lazy_static::lazy_static;
use std::collection::HashMap;
use std::sync::Mutex;

// Keep in mind that the hash is used to reference to the string that is located in global table.
lazy_static! {
	static ref GLOBAL_AI_STRING_HASHMAP: Mutex<HashMap<String, u64>> = Mutex::new(HashMap::new());
}

pub struct AIString {
	value: u64
}

impl AIString {
	fn new(&self, string: String) -> u64 {
		self.value = djb2_hash(string)
	}
}

fn insert_to_hashmap(key: String, value: u64) {
	let mut table = GLOBAL_AI_STRING_HASHMAP.lock().unwrap();
	table.insert(key.to_lowercase(), value);
}

fn get_from_hashmap(key: String) -> Option<u64> {
    let table = GLOBAL_AI_STRING_HASHMAP.lock().unwrap();
    table.get(key.to_lowercase()).cloned()
}

// Sourced from http://www.cse.yorku.ca/~oz/hash.html
fn djb2_hash(string: String) -> u64 {
	let bytes: &[u8] = string.to_lowercase().as_bytes(); // Byte string literal
	let hash: u64 = 5381;

	for &c in bytes {
		hash = ((hash << 5) + hash) + c;
	}

	insert_hash_to_map(string, hash);
	hash
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn djb2_implementation() {
		let str = String::from("example_string");
		let result = hash(str);
		let table = get_from_hashmap(str);
		println!("Hash: {}", result);
		assert_eq!(result, retrieved_value);
	}
}