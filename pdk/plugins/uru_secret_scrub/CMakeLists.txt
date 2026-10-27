cmake_minimum_required(VERSION 3.14)
project(uru_secret_scrub C)

set(CMAKE_C_STANDARD 99)
set(CMAKE_C_STANDARD_REQUIRED ON)

include_directories(${CMAKE_CURRENT_SOURCE_DIR}/../../include)

add_library(uru_secret_scrub SHARED uru_secret_scrub.c)

set_target_properties(uru_secret_scrub PROPERTIES
    PREFIX ""
    OUTPUT_NAME "uru_secret_scrub"
)
