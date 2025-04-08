#ifndef GAIL_H
#define GAIL_H

#include "base/AIActionBase.h"
#include "base/AICharacter.h"
#include "base/AIWorld.h"
#include "core/object/ref_counted.h"

class Gail : public AIActionBase {
	GDCLASS(Gail, RefCounted);

protected:
	static void _bind_methods();

public:
	String do_test(String t_txt);
};

#endif