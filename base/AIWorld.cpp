#include "AIWorld.h"

AISettings::AIWorld world;

World::World(AISettings::AIWorld newWorld) : World(newWorld) {
	world = newWorld;
}

AISettings::AIWorld get_world() {
	return world;
}
