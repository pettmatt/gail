#ifndef JSON_PARSER_H
#define JSON_PARSER_H

#include <iostream>
#include "simdjson.h"

using namespace simdjson;

ondemand::document json_parse(std::string_view filename);

#endif