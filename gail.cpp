#include "gail.h"

String Gail::do_test(String t_txt) {
	//convert Godot String to Godot CharString to C string
	return t_txt.ascii().get_data();
}

void Gail::_bind_methods() {
	ClassDB::bind_method(D_METHOD("do_test", "txt"), &Gail::do_test);
}

Gail::Gail() {}