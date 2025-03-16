#ifndef GAIL_H
#define GAIL_H

#include "core/object/ref_counted.h"

class Gail : public RefCounted {
	GDCLASS(Gail, RefCounted);

	protected:
		static void _bind_methods();

	public:
		bool do_test(String t_txt);

		Gail();
};

#endif