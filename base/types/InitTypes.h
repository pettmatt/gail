#ifndef AI_INITTYPES_H
#define AI_INITTYPES_H

#include "core/object/ref_counted.h"

namespace Types {

	struct Name {
		String firstName;
		String lastName;
	};

	struct TCharacter {
		Name name; 	// Does the AI need access to these parameters?
		String race; 	// Race could be used to change how AIs behave towards other races.
		int id; 		// Might be useless.
		int skills[15]; // The sizes needs to be changed later.
		int motives[10];
		Vector3 position;
		String homeTown;
	};

	struct TWorld {
		Vector3 shape[100];
		Vector3 heights[100];
		Vector3 lows[100];
	};

}

#endif