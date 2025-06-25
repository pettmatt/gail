// Convertor contains all the necessary logic to convert 
// engine objects to useable within the Gail library.

pub mod godot_convertor {
	mod from_gail {}
	pub mod to_gail {
		use std::fmt;
		use godot::prelude::*;
		use godot::classes::Node3D;

		#[derive(PartialEq, Default)]
		pub struct WorldData {
			valid_children: Vec<Gd<Node3D>>,
			important_nodes: Vec<Gd<Node3D>>
		}

		impl fmt::Debug for WorldData {
			fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
				write!(f, "WorldData Node3Ds:\n{:?},\n{:?}", self.valid_children, self.important_nodes)
			}
		}

		pub fn initialize_world_data(world_node: &Node3D) -> WorldData {
			let children = world_node.get_children();
			let mut valid_children = Vec::new();
			let mut important_nodes = Vec::new();

			let indicators = Vec::from(["contains_ground"]);
			let find = Vec::from(["walkable_ground"]);

			// Checks if object is Node3D, currently only buildings and obsticles should have direct Node3D type.
			for child in children.iter_shared() {
				let result: Result<Gd<Node3D>, Gd<Node>> = child.try_cast::<Node3D>();

				if let Ok(node) = result {
					let found_nodes = find_nodes_with_groups(&node, &indicators, &find);

					if !found_nodes.is_empty() {
						important_nodes.extend(found_nodes)
					} else {
						valid_children.push(node);
					}
				}
			};

			WorldData { valid_children, important_nodes }
		}

		fn find_nodes_with_groups<'a>(node: &'a Gd<Node3D>, indicator_for_deep_search: &[&str], find_groups: &[&str]) -> Vec<Gd<Node3D>> {
			let mut result_nodes = Vec::new();

			let should_search_deeper = indicator_for_deep_search
				.iter()
				.any(|&group_name| node.is_in_group(group_name));

			if should_search_deeper {
				let children = node.get_children();
				for child in children.iter_shared() {
					if let Ok(child_node) = child.try_cast::<Node3D>() {
						let child_results = find_nodes_with_groups(&child_node, indicator_for_deep_search, find_groups);
						result_nodes.extend(child_results);
					}
				}
			}
		
			if find_groups.iter().any(|&group_name| node.is_in_group(group_name)) {
				result_nodes.push(node.clone());
			}
		
			result_nodes
		}
	}
}
