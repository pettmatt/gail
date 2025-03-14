#include "register_types.h"

// #include "core/object/class_db.h"
#include "gail.h"

void initialize_gail_module(ModuleInitializationLevel t_level) {
	if (t_level != MODULE_INITIALIZATION_LEVEL_SCENE) {
		return;
	}

	ClassDB::register_class<GAIL>();
}

void uninitialize_gail_module(ModuleInitializationLevel t_level) {
	// Nothing to do, for now
}