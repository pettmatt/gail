#ifndef GAIL_REGISTER_TYPES_H
#define GAIL_REGISTER_TYPES_H

#include "modules/register_module_types.h"

void initialize_gail_module(ModuleInitializationLevel p_level);
void uninitialize_gail_module(ModuleInitializationLevel p_level);
// The function needs to include the module name, in this case "gail"

#endif