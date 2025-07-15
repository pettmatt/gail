// The inspector is meant to hook Gail seamlessly to game engine (if the engine has an inspector).
// Documentation: https://docs.godotengine.org/en/stable/classes/class_editorinspectorplugin.html#class-editorinspectorplugin

// This file doesn't hold the implementation. It only holds custom element implementation that are used in the lib-file.

pub mod inspector {
	use godot::classes::{
		Button, EditorInspectorPlugin, EditorPlugin, EditorProperty, IEditorInspectorPlugin,
		IEditorPlugin, IEditorProperty, Control
	};
	use godot::{global, init};
	use godot::prelude::*;
	use rand::Rng;

	struct GailInspector {
	}
	
	#[derive(GodotClass)]
	#[class(tool, no_init, base=EditorProperty)]
	struct GailTestEditor {
		base: Base<EditorProperty>,
		button: Option<Gd<Button>>,
	}

	#[godot_api]
	impl IEditorProperty for GailTestEditor {
		fn enter_tree(&mut self) {
			// Create button element.
			let mut button = Button::new_alloc();

			// Add handler for this button, handle_press will be define in another impl.
			button.connect("pressed", &self.base().callable("handle_press"));
			button.set_text("Randomize");
	
			// Save pointer to the button into struct.
			self.button = Some(button.clone());
			self.base_mut().add_child(&button.upcast::<Control>());
		}

		fn exit_tree(&mut self) {
			// Remove element from inspector when this plugin unmount:
			if let Some(button) = self.button.take() {
				self.base_mut().remove_child(&button.upcast::<Control>());
			} else {
				// Log error if button disappeared before
				godot_error!("Button wasn't found in exit_tree");
			}
		}

		// #[func]
		// fn _init(&mut self) {
		// 	let button = Button::new_alloc();
		// 	self.property_control = button.upcast();
		// 	self.add_child(self.property_control.clone());
		// 	self.add_focusable(self.property_control.clone());
		// 	self.refresh_control_text();
		// 	self.property_control.connect(
		// 		"pressed".into(),
		// 		self.base().to_variant().callable("_on_button_pressed"),
		// 	);
		// }

		// #[func]
		// fn _on_button_pressed(&mut self) {
		// 	// Ignore the signal if the property is currently being updated.
		// 	if self.updating {
		// 		return;
		// 	}
	
		// 	// Generate a new random integer between 0 and 99.
		// 	self.current_value = rand::random::<i32>() % 100;
		// 	self.refresh_control_text();
		// 	self.emit_changed(self.get_edited_property(), self.current_value);
		// }

		// #[func]
		// fn _update_property(&mut self) {
		// 	// Read the current value from the property.
		// 	let new_value = self
		// 		.get_edited_object()
		// 		.bind()
		// 		.get(self.get_edited_property())
		// 		.to::<i32>();
	
		// 	if new_value == self.current_value {
		// 		return;
		// 	}
	
		// 	// Update the control with the new value.
		// 	self.updating = true;
		// 	self.current_value = new_value;
		// 	self.refresh_control_text();
		// 	self.updating = false;
		// }
	
		// #[func]
		// fn refresh_control_text(&mut self) {
		// 	self.property_control.set_text(format!("Spawned {} NPCs", self.current_value));
		// }
	}

	#[godot_api]
	impl GailTestEditor {
		#[func]
		fn handle_press(&mut self) {
			// Update value by button click:
			// - Take property name, randomize number.
			// - Send property name and random number to Godot engine to update value.
			// - Update button text.
			let property_name = self.base().get_edited_property();
			let num = rand::rng().random_range(0..100);

			godot_print!("Randomize! {num} for {property_name}");

			self.base_mut()
				.emit_changed(&property_name, &num.to_variant());

			if let Some(mut button) = self.button.clone() {
				let text = format!("Randomize: {num}");
				button.set_text(&text);
			} else {
				// Print error of something went wrong
				godot_error!("Button wasn't found in handle_press");
			}
		}
	}
}