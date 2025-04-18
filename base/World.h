#ifndef WORLD_H
#define WORLD_H

#include "core/object/ref_counted.h"
#include "types/InitTypes.h"

class World {
public:
	Vector3 shape[100];
	Vector3 heights[100];
	Vector3 lows[100];

	World();
	World(Types::TWorld worldDetails);

	Types::TWorld get_world();
};

#endif