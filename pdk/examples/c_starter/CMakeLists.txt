cmake_minimum_required(VERSION 3.14)
project(uru_sample_c_plugin C)

set(CMAKE_C_STANDARD 99)
set(CMAKE_C_STANDARD_REQUIRED ON)

include_directories(${CMAKE_CURRENT_SOURCE_DIR}/../../include)

add_library(uru_sample_c_plugin SHARED plugin_main.c)

set_target_properties(uru_sample_c_plugin PROPERTIES
    PREFIX ""
    OUTPUT_NAME "uru_sample_c_plugin"
)
