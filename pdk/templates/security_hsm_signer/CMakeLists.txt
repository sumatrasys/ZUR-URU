cmake_minimum_required(VERSION 3.16)
project(uru_sec_hsm C)

set(CMAKE_C_STANDARD 11)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

add_library(uru_sec_hsm SHARED plugin_main.c)
target_include_directories(uru_sec_hsm PRIVATE ../../include)

if(MSVC)
    target_compile_options(uru_sec_hsm PRIVATE /W4 /O2)
else()
    target_compile_options(uru_sec_hsm PRIVATE -Wall -Wextra -O3)
endif()

