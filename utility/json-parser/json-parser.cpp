#include <iostream>
#include "simdjson.h"

using namespace simdjson;

namespace jsonparser {
	ondemand::document json_parse(std::string_view filename) {
		ondemand::parser parser;
	    padded_string json = padded_string::load(filename);
    	ondemand::document doc = parser.iterate(json);
		return doc;
	}
}
