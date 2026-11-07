cmake_minimum_required(VERSION 3.16)
project(uru_geo_lidar C)

set(CMAKE_C_STANDARD 11)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

add_library(uru_geo_lidar SHARED plugin_main.c)
target_include_directories(uru_geo_lidar PRIVATE ../../include)

if(MSVC)
    target_compile_options(uru_geo_lidar PRIVATE /W4 /O2)
else()
    target_compile_options(uru_geo_lidar PRIVATE -Wall -Wextra -O3)
endif()

