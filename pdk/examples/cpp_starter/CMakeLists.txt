cmake_minimum_required(VERSION 3.20)
project(uru_fintech_tick CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

include_directories(${CMAKE_CURRENT_SOURCE_DIR}/../../include)

add_library(uru_fin_tick SHARED plugin_main.cpp)
set_target_properties(uru_fin_tick PROPERTIES PREFIX "")

