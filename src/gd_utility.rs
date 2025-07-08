pub mod node_tree {
	use std::{any::Any, error::Error};
	use godot::{classes::{Node, Node3D, PackedScene}, global::godot_print, obj::{GodotClass, Inherits, NewAlloc}, tools::load};
	use godot::builtin::Vector3;
	use godot::obj::Gd;

	pub fn load_node<T>(mut parent_node: Gd<Node3D>, node_model_path: &str) -> Option<Gd<T>>
	where
		T: GodotClass + Inherits<Node>
	{
		// Add to a group to make it easy to retrieve later
		let node_asset = load::<PackedScene>(node_model_path);
		let instance = node_asset.try_instantiate_as::<Node>();

		if let Some(instance) = instance {
			let node = instance.cast::<T>();
			parent_node.add_child(&node);
			return (Some(node));
		} else {
			godot_print!("Load_node::Error: Couldn't load an asset to scene tree.")
		}

		None
	}
}
