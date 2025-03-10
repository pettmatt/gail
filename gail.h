#ifndef GAIL_H
#define GAIL_H

#include "core/object/gail_test.h"

class GAIL : public GailTest {
	GDCLASS(GAIL, GailTest);

	protected:
		static void _bind_methods();

	public:
		bool do_test(String t_txt);

		GAIL();
};

#endif