// Strings are tremendously useful, but they also take up an unreasonable amount of space and are slow to compare.
// Because the library follows more or less GAIA's solutions we're going to use the djb2 hash function.
// djb2 source: http://www.cse.yorku.ca/~oz/hash.html
use lazy_static::lazy_static;
use std::collection::HashMap;
use std::sync::Mutex;

// Keep in mind that the hash is used to reference to the string that is located in global table.

// Consider wrapping hash map in Mutex for thread safety if needed later on.
lazy_static! {
	static ref GLOBAL_STRING_HASHMAP: Mutex<HashMap<String, u64>> = Mutex::new(HashMap::new());
}

pub fn insert_to_hashmap(key: String, value: u64) {
	let mut table = GLOBAL_STRING_HASHMAP.lock().unwrap();
	table.insert(key.to_lowercase(), value);
}

pub fn get_from_hashmap(key: String) -> Option<u64> {
    let table = GLOBAL_STRING_HASHMAP.lock().unwrap();
    table.get(key.to_lowercase()).cloned()
}

pub fn hash(string: String) -> u64 {
	let bytes: &[u8] = string.to_lowercase().as_bytes();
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
		let str = String::from("example_string"); // Byte string literal
		let result = hash(str);
		let table = get_from_hashmap(str);
		println!("Hash: {}", result);
		assert_eq!(result, retrieved_value);
	}
}