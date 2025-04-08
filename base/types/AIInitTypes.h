#ifndef AI_CONSTRUCTOR_H
#define AI_CONSTRUCTOR_H

#include "core/object/ref_counted.h"

namespace AISettings {

	struct AICharacter {
		String name; 	// Does the AI need access to these parameters?
		String race; 	// Race could be used to change how AIs behave towards other races.
		int id; 		// Might be useless.
		int skills[50]; // The sizes needs to be changed later.
		int motives[10];
		Vector3 position;
	};

	struct AIWorld {};

}

#endif