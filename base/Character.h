#ifndef CHARACTER_H
#define CHARACTER_H

#include "core/object/ref_counted.h"
#include "types/InitTypes.h"
#include <string>

class Character {
public:
	std::string id;
	Types::Name name;
	String race;
	int skills[15];
	int motives[10];
	Vector3 position;
	String homeTown;

	Character();
	Character(Types::TCharacter characterDetails);

	Vector3 move_random(Vector3 range[]) { return Vector3(); };
	Vector3 move_with_intent(Vector3 range[], Vector3 goal) { return Vector3(); };
	Vector3 move_flee(Types::TCharacter target) { return Vector3(); };
	void move_arrive(Types::TCharacter target) {};
};

#endif