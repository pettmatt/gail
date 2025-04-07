#ifndef GAIL_H
#define GAIL_H

#include "base/AIActionBase.h"
#include "core/object/ref_counted.h"

class Gail : public AIActionBase {
	GDCLASS(Gail, RefCounted);

protected:
	static void _bind_methods();

public:
	String do_test(String t_txt);
	Vector3 move_flee();
	void move_arrive();
	Vector3 move_random(Vector3 range[]);
	Vector3 move_with_intent(Vector3 range[], Vector3 endPoint);
	Gail();
};

#endif