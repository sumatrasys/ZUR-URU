cmake_minimum_required(VERSION 3.16)
project(uru_ai_tensor_shuffler C)

set(CMAKE_C_STANDARD 11)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

add_library(uru_ai_tensor_shuffler SHARED plugin_main.c)
target_include_directories(uru_ai_tensor_shuffler PRIVATE ../../include)

if(MSVC)
    target_compile_options(uru_ai_tensor_shuffler PRIVATE /W4 /O2)
else()
    target_compile_options(uru_ai_tensor_shuffler PRIVATE -Wall -Wextra -O3)
endif()

