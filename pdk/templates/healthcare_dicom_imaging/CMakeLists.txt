cmake_minimum_required(VERSION 3.16)
project(uru_med_dicom C)

set(CMAKE_C_STANDARD 11)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

add_library(uru_med_dicom SHARED plugin_main.c)
target_include_directories(uru_med_dicom PRIVATE ../../include)

if(MSVC)
    target_compile_options(uru_med_dicom PRIVATE /W4 /O2)
else()
    target_compile_options(uru_med_dicom PRIVATE -Wall -Wextra -O3)
endif()

