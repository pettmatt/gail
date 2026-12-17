use crate::base::data::interactions::{InteractionsFile, ObjectDef};
use godot::classes::{Area3D, CharacterBody3D, CollisionShape3D, Node3D, Shape3D, SphereShape3D, StaticBody3D};
use godot::obj::Gd;
use godot::prelude::Vector3;

/// A world node the AI knows about: either an interaction target
/// ("smart object") or a passive area-effect emitter. Discovered by matching
/// node names against the keys of `interactions.json`.
#[derive(Debug, Clone)]
pub struct SmartObject {
	pub name: String,
	pub position: Vector3,
	/// Radius of the passive area effect, read from the node's sphere shape
	/// when available, otherwise from JSON.
	pub area_radius: f32,
	pub interactions: Vec<crate::base::data::interactions::InteractionDef>,
	pub area_effects: Vec<crate::base::data::interactions::AreaEffectDef>,
}

impl SmartObject {
	pub fn has_interactions(&self) -> bool {
		!self.interactions.is_empty()
	}

	/// Longest interaction range; used as the default arrival distance.
	pub fn max_interaction_range(&self) -> f32 {
		self.interactions.iter().map(|i| i.range).fold(0.0, f32::max)
	}
}

/// Result of scanning the game world: NPCs to drive and objects to use.
#[derive(Debug, Default)]
pub struct WorldScan {
	pub npcs: Vec<Gd<CharacterBody3D>>,
	pub objects: Vec<SmartObject>,
}

/// Scans direct children of `world`:
///  * `CharacterBody3D` children become AI-driven agents,
///  * `StaticBody3D`/`Area3D` children whose name matches an entry in
///    `interactions.json` become smart objects. Area3D is the right node for
///    passive emitters, a solid StaticBody3D with a large radius would wall
///    the NPCs out of everything inside it.
pub fn scan_world(world: &Gd<Node3D>, definitions: &InteractionsFile) -> WorldScan {
	let mut scan = WorldScan::default();

	for child in world.get_children().iter_shared() {
		if let Ok(body) = child.clone().try_cast::<CharacterBody3D>() {
			scan.npcs.push(body);
			continue;
		}

		let object_3d = child
			.clone()
			.try_cast::<StaticBody3D>()
			.map(|node| node.upcast::<Node3D>())
			.or_else(|node| node.try_cast::<Area3D>().map(|area| area.upcast::<Node3D>()));

		if let Ok(node) = object_3d {
			let name = node.get_name().to_string();

			if let Some(definition) = definitions.objects.get(&name) {
				scan.objects.push(build_smart_object(&name, &node, definition));
			}
		}
	}

	scan
}

fn build_smart_object(name: &str, node: &Gd<Node3D>, definition: &ObjectDef) -> SmartObject {
	let position = node.get_position();
	let shape_radius = sphere_radius(node);
	let area_radius = if node.has_meta("radius") {
		let value = node.get_meta("radius");
		value.try_to::<f32>().unwrap_or(0.0)
	} else {
		shape_radius
			.or(definition.radius)
			.unwrap_or(0.0)
	};

	SmartObject {
		name: name.to_string(),
		position,
		area_radius,
		interactions: definition.interactions.clone(),
		area_effects: definition.area_effects.clone(),
	}
}

/// Reads the radius from the first CollisionShape3D child holding a SphereShape3D.
fn sphere_radius(node: &Gd<Node3D>) -> Option<f32> {
	for child in node.get_children().iter_shared() {
		if let Ok(collision) = child.clone().try_cast::<CollisionShape3D>() {
			if let Some(shape) = collision.get_shape() {
				if let Ok(sphere) = shape.try_cast::<SphereShape3D>() {
					return Some(sphere.get_radius());
				}
			}
		}
	}
	None
}
