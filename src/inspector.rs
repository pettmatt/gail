// The inspector is meant to hook Gail seamlessly to game engine (if the engine has an inspector).
// Documentation: https://docs.godotengine.org/en/stable/classes/class_editorinspectorplugin.html#class-editorinspectorplugin

// This file doesn't hold the implementation. It only holds custom element implementation that are used in the lib-file.

pub mod inspector {
	use godot::prelude::*;
	use godot::{classes::{Button, EditorProperty}, obj::{Base, Gd, NewAlloc}, prelude::GodotClass};

	#[derive(GodotClass)]
	#[class(tool, base=EditorProperty)]
	struct GailInspector {
		// base: Base<EditorProperty>,
		#[export]
		property_control: Gd<Button>,
		current_value: i32,
		updating: bool
	}

	#[godot_api]
	impl GailInspector {
		#[func]
		fn _init(&mut self) {
			let button = Button::new_alloc();
			self.property_control = button.upcast();
			self.add_child(self.property_control.clone());
			self.add_focusable(self.property_control.clone());
			self.refresh_control_text();
			self.property_control.connect(
				"pressed".into(),
				self.base().to_variant().callable("_on_button_pressed"),
			);
		}

		#[func]
		fn _on_button_pressed(&mut self) {
			// Ignore the signal if the property is currently being updated.
			if self.updating {
				return;
			}
	
			// Generate a new random integer between 0 and 99.
			self.current_value = rand::random::<i32>() % 100;
			self.refresh_control_text();
			self.emit_changed(self.get_edited_property(), self.current_value);
		}

		#[func]
		fn _update_property(&mut self) {
			// Read the current value from the property.
			let new_value = self
				.get_edited_object()
				.bind()
				.get(self.get_edited_property())
				.to::<i32>();
	
			if new_value == self.current_value {
				return;
			}
	
			// Update the control with the new value.
			self.updating = true;
			self.current_value = new_value;
			self.refresh_control_text();
			self.updating = false;
		}
	
		#[func]
		fn refresh_control_text(&mut self) {
			self.property_control.set_text(format!("Spawned {} NPCs", self.current_value));
		}
	}
}