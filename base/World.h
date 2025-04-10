#ifndef AI_WORLD_H
#define AI_WORLD_H

#include "core/object/ref_counted.h"
#include "types/AIInitTypes.h"

class World {
public:
	static World newWorld() {
		return World();
	};
	World();

	AISettings::World get_world() {};
};

#endif