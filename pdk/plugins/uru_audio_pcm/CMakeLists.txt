cmake_minimum_required(VERSION 3.14)
project(uru_audio_pcm C)

set(CMAKE_C_STANDARD 99)
set(CMAKE_C_STANDARD_REQUIRED ON)

include_directories(${CMAKE_CURRENT_SOURCE_DIR}/../../include)

add_library(uru_audio_pcm SHARED uru_audio_pcm.c)

set_target_properties(uru_audio_pcm PROPERTIES
    PREFIX ""
    OUTPUT_NAME "uru_audio_pcm"
)
