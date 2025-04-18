#ifndef GAIL_H
#define GAIL_H

#include "core/object/ref_counted.h"
#include "base/AIActionBase.h"
#include "base/Character.h"
#include "base/World.h"

class Gail : public AIActionBase {
	GDCLASS(Gail, RefCounted);

protected:
	static void _bind_methods();

public:
	String do_test(String t_txt);
	Character create_character(Types::TCharacter characterDetails);
	World create_world(Types::TWorld worldDetails);
};

#endif