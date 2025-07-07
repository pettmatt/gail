pub mod node_tree {
	use std::{any::Any, error::Error};
	use godot::{classes::{Node, Node3D}, global::godot_print, obj::NewAlloc};
	use godot::builtin::Vector3;
	use godot::obj::Gd;

	pub fn spawn_node(parent_node: &Gd<Node3D>, node_model_path: &str, name: Option<&str>, group: Option<&str>) {
		// Remove parent, so it can be "reparented" to Gail node.
		// Shouldn't affect the original instance of the node.
		// ----
		// We're not using existing node as the "base", 
		// so removing parent shouldn't be needed.
		// if let Some(mut parent) = parent_node.get_parent() {
		// 	parent.remove_child(&node);
		// }

		// Add to a group to make it easy to retrieve later
		let mut node = Node3D::new_alloc();
		let gail_group = group.unwrap_or(&"");
		let node_name = name.unwrap_or(&"");

		if gail_group.len() > 0 {
			node.add_to_group(gail_group);
		}
		if node_name.len() > 0 {
			node.set_name(node_name);
		} else {
			let sub_name = format!("node_{}", node.get("id"));
			node.set_name(&sub_name);
		}

		node.set_position(Vector3::new(0.0, 0.0, 0.0));

		// self.base_mut().add_child(&parent_node);

		// let owner: Gd<Node> = self.base().clone().upcast::<Node>();
		node.set_owner(parent_node);

		// For some reason the agents are not showing in the scene tree

		godot_print!("Node spawned {}", node_model_path);
	}
}
