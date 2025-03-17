#include "register_types.h"

#include "core/object/class_db.h"
#include "gail.h"

void initialize_gail_module(ModuleInitializationLevel p_level) {
	if (p_level != MODULE_INITIALIZATION_LEVEL_SCENE) {
		return;
	}

	ClassDB::register_class<Gail>();
}

void uninitialize_gail_module(ModuleInitializationLevel p_level) {
	// Nothing to do, for now

	if (p_level != MODULE_INITIALIZATION_LEVEL_SCENE) {
		return;
	}
}