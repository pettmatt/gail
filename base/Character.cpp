#include "Character.h"

Character::Character() {}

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
