pub mod json {
	use godot::classes::{file_access, FileAccess, Json, ProjectSettings};
	use godot::prelude::*;
	use serde::de::DeserializeOwned;
	use serde_json::Result;
	use std::fs::File;
	use std::io::Read;

	/// Reads a JSON file into a serde type.
	///
	/// Two access paths are attempted:
	///  1. Godot's `FileAccess` (works for res:// paths registered in the
	///     resource system),
	///  2. a direct OS read of the globalized path, needed for directories
	///     covered by `.gdignore` (like `gail/`), which Godot's resource
	///     system does not see at all.
	pub fn read_json<T: DeserializeOwned>(file_path: &str) -> Result<T> {
		let text = read_text(file_path)
			.unwrap_or_else(|| panic!("Gail: couldn't read JSON file: {file_path}"));
		serde_json::from_str(&text)
	}

	/// Reads a whole text file through Godot, falling back to the OS.
	pub fn read_text(file_path: &str) -> Option<String> {
		if FileAccess::file_exists(file_path) {
			let file = FileAccess::open(file_path, file_access::ModeFlags::READ)?;
			return Some(file.get_as_text().to_string());
		}

		let os_path = if file_path.starts_with("res://") || file_path.starts_with("user://") {
			String::from(ProjectSettings::singleton().globalize_path(file_path))
		} else {
			file_path.to_string()
		};

		std::fs::read_to_string(os_path).ok()
	}

	pub fn read_json_file_godot(file_path: &str) -> Option<Variant> {
		if !FileAccess::file_exists(file_path) {
			println!("File doesn't exist.");
			return None;
		}

		let file = FileAccess::open(file_path, file_access::ModeFlags::READ)?;
		let json = file.get_as_text();
		let mut json_object = Json::new_gd();
		json_object.parse(&json);
		Some(json_object.get_data())
	}
}
