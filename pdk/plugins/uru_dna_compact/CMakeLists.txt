cmake_minimum_required(VERSION 3.14)
project(uru_dna_compact C)

set(CMAKE_C_STANDARD 99)
set(CMAKE_C_STANDARD_REQUIRED ON)

include_directories(${CMAKE_CURRENT_SOURCE_DIR}/../../include)

add_library(uru_dna_compact SHARED uru_dna_compact.c)

set_target_properties(uru_dna_compact PROPERTIES
    PREFIX ""
    OUTPUT_NAME "uru_dna_compact"
)
