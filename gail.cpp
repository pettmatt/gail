#include "gail.h"

float cal_velocity() {
	return 0.0f;
}

String Gail::do_test(String t_txt) {
	const char* c_str = t_txt.ascii().get_data();
	return String(c_str);
}

// ------------------------------------------------------------------
// This file should expose only necessary methods to the game engine.
// For example, normally the navigation methods shouldn't be exposed,
// but in some cases we could want to force the AI to move in specific way,
// for example in cutscenes or in scripted moments.

// The AI should have a state-machine that chooses what the AI does.
// But for testing this structure is fine for now.
// Later on the AI should work independetly.
Vector3 Gail::move_random(Vector3 range[]) {}

Vector3 Gail::move_with_intent(Vector3 range[], Vector3 goal) {
	// Function calculates the next logical point to move to before calculating 
	// the next logical point, this continues until the AI has reached to its goal.

	// Goal should be put to the local blackboard.
}

Vector3 Gail::move_flee() {
	// Should calculate the target point, which is the save point to flee to.
	return character.position - target.position;
}

void Gail::move_arrive() {
	float maxSpeed = 10.0f;
	float stoppingRadius = 0.5f;
	float timeToTarget = 0.25f;
	Vector3 velocity = target.position - character.position;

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

void Gail::_bind_methods() {
	ClassDB::bind_method(D_METHOD("do_test", "txt"), &Gail::do_test);
}

Gail::Gail() {}