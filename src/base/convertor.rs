// Convertor contains all the necessary logic to convert 
// engine objects to useable within the Gail library.

pub mod godot_convertor {
	mod from_gail {}
	pub mod to_gail {
		use godot::prelude::*;
		use godot::classes::Node3D;

		pub struct WorldData<'a> {
			valid_children: Vec<&'a Gd<Node3D>>,
			important_nodes: Vec<&'a Gd<Node3D>>
		}

		pub fn initialize_world_data(world_node: &Node3D) -> WorldData {
			let children = world_node.get_children();
			let mut valid_children = Vec::new();
			let mut important_nodes = Vec::new();

			let indicators = Vec::from(["contains_ground"]);
			let find = Vec::from(["walkable_ground"]);

			// Checks if object is Node3D, currently only buildings and obsticles should have direct Node3D type.
			for child in children.iter_shared() {
				let result = child.try_cast::<Node3D>();

				if let Ok(node) = result {
					let found = find_nodes_with_groups(node, indicators, find);

					if found.len() > 0 {
						important_nodes.append(&mut found);
					} else {
						valid_children.push(&node);
					}
				}
			};

			WorldData { valid_children, important_nodes }
		}

		fn find_nodes_with_groups(node: Gd<Node3D>, indicator_for_deep_search: Vec<&str>, find_groups: Vec<&str>) -> Vec<Gd<Node3D>> {
			let mut result_nodes = Vec::new();
		
			// Check if the current node is in any of the indicator groups
			let should_search_deeper = indicator_for_deep_search.iter().any(|&group_name| {
				node.is_in_group(group_name)
			});
		
			// If the node is in an indicator group, search its children
			if should_search_deeper {
				let children = node.get_children();
				for child in children.iter_shared() {
					// Recursively search children
					let mut child_results = find_nodes_with_groups(child, indicator_for_deep_search.clone(), find_groups.clone());
					result_nodes.append(&mut child_results);
				}
			}
		
			// Check if the current node is in any of the find groups
			if find_groups.iter().any(|&group_name| node.is_in_group(group_name)) {
				result_nodes.push(node);
			}
		
			result_nodes
		}
	}
}