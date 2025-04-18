#include "Character.h"
#include "uuid_v4.h"
#include "json-parser.h"

UUIDv4::UUIDGenerator<std::mt19937_64> uuidGenerator;
UUIDv4::UUID uuid = uuidGenerator.getUUID();

using namespace jsonparser;

ondemand::document placeholder = json_parse("values/placeholder.json");

Character::Character() {
	id = uuid.bytes();
	name.firstName = String(placeholder["character"]["name"]["first"]);
	name.lastName = String(placeholder["character"]["name"]["last"]);
	race = String(placeholder["character"]["race"]);
}

Character::Character(Types::TCharacter characterDetails) : Character() {
	id = uuid.bytes();
	name.firstName = characterDetails.name.firstName;
	name.lastName = characterDetails.name.lastName;
	homeTown = characterDetails.homeTown;
	race = characterDetails.race;
	std::fill_n(characterDetails.skills, std::size(characterDetails.skills), skills);
	std::fill_n(characterDetails.motives, std::size(characterDetails.motives), motives);
}

// The AI should have a state-machine that chooses what the AI does.
// But for testing this structure is fine for now.
// Later on the AI should work independetly.
Vector3 Character::move_random(Vector3 range[]) {}

Vector3 Character::move_with_intent(Vector3 range[], Vector3 goal) {
	// Function calculates the next logical point to move to before calculating 
	// the next logical point, this continues until the AI has reached to its goal.

	// Goal should be put to the local blackboard.
}

Vector3 Character::move_flee(Types::TCharacter target) {
	// Should calculate the target point, which is the save point to flee to.
	// return character.position - target.position;
}

void Character::move_arrive(Types::TCharacter target) {
	float maxSpeed = 10.0f;
	float stoppingRadius = 0.5f;
	float timeToTarget = 0.25f;
	Vector3 velocity = target.position; // - character.position;

	if (velocity.length() < stoppingRadius) {
		return;
	}

	velocity /= timeToTarget;

	if (velocity.length() > maxSpeed) {
		velocity.normalize();
		velocity *= maxSpeed;
	}

	// character.orientation = orientationFaceTarget(character.orientation, velocity)
}
