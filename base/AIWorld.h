#ifndef AI_WORLD_H
#define AI_WORLD_H

#include "core/object/ref_counted.h"
#include "types/AIInitTypes.h"

class World {
private:
	AISettings::AIWorld world;

public:
	World(AISettings::AIWorld newWorld);
	AISettings::AIWorld get_world();
};

#endif