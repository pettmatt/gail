#ifndef WORLD_H
#define WORLD_H

#include "core/object/ref_counted.h"
#include "types/InitTypes.h"

class World {
public:
	static World newWorld() {
		return World();
	};
	World();

	Types::TWorld get_world();
};

#endif