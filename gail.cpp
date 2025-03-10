#include "gail.h"

bool GAIL::do_test(String t_txt) {
	//convert Godot String to Godot CharString to C string
	return do_test(p_txt.ascii().get_data());
}

void GAIL:_bind_methods() {
	ClassDB::bind_method(D_METHOD("do_test", "txt"), &GAIL::do_test);
}

GAIL::GAIL {
	gail_initialize(true, 1);
}