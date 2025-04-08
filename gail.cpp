#include "gail.h"

float cal_velocity() {
	return 0.0f;
}

String Gail::do_test(String t_txt) {
	const char* c_str = t_txt.ascii().get_data();
	return String(c_str);
}

void Gail::_bind_methods() {
	ClassDB::bind_method(D_METHOD("do_test", "txt"), &Gail::do_test);
}

// ------------------------------------------------------------------
// This file should expose only necessary methods to the game engine.

AISettings::AICharacter Character(AISettings::AICharacter newCharacter) {};
AISettings::AIWorld World(AISettings::AIWorld newWorld) {};