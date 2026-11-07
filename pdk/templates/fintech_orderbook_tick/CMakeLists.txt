cmake_minimum_required(VERSION 3.16)
project(uru_fin_orderbook C)

set(CMAKE_C_STANDARD 11)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

add_library(uru_fin_orderbook SHARED plugin_main.c)
target_include_directories(uru_fin_orderbook PRIVATE ../../include)

if(MSVC)
    target_compile_options(uru_fin_orderbook PRIVATE /W4 /O2)
else()
    target_compile_options(uru_fin_orderbook PRIVATE -Wall -Wextra -O3 -mavx2)
endif()

