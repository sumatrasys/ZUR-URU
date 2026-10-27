cmake_minimum_required(VERSION 3.18)
project(uru_sample_cuda_plugin LANGUAGES CXX CUDA)

set(CMAKE_CUDA_STANDARD 14)
set(CMAKE_CUDA_STANDARD_REQUIRED ON)

include_directories(${CMAKE_CURRENT_SOURCE_DIR}/../../include)

add_library(uru_sample_cuda_plugin SHARED cuda_plugin.cu)

set_target_properties(uru_sample_cuda_plugin PROPERTIES
    PREFIX ""
    OUTPUT_NAME "uru_sample_cuda_plugin"
    CUDA_SEPARABLE_COMPILATION ON
)
