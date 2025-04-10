#ifndef CHARACTER_H
#define CHARACTER_H

#include "core/object/ref_counted.h"
#include "types/AIInitTypes.h"

class Character {
public:
	static Character newCharacter() { return Character(); };
	Character();

	Vector3 move_random(Vector3 range[]) { return Vector3(); };
	Vector3 move_with_intent(Vector3 range[], Vector3 goal) { return Vector3(); };
	Vector3 move_flee(AISettings::Character target) { return Vector3(); };
	void move_arrive(AISettings::Character target) const {};
};

#endif