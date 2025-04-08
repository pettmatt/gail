#ifndef AI_CHARACTER_H
#define AI_CHARACTER_H

#include "core/object/ref_counted.h"
#include "types/AIInitTypes.h"

class Character {
private:
	AISettings::AICharacter character;

public:
	Character(AISettings::AICharacter newCharacter);
	Vector3 move_random(Vector3 range[]);
	Vector3 move_with_intent(Vector3 range[], Vector3 goal);
	Vector3 move_flee(AISettings::AICharacter target);
	void move_arrive(AISettings::AICharacter target);
};

#endif