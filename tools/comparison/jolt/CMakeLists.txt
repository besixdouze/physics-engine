# Kill-test harness for Jolt Physics (docs/ROADMAP.md G2.7). Not part of the engine.
# Built by tools/comparison/build_cpp.bat, which passes JOLT_SRC: a checkout of
# https://github.com/jrouwe/JoltPhysics at the release tag v5.7.0.
cmake_minimum_required(VERSION 3.22)
project(kt_jolt LANGUAGES CXX)

set(JOLT_SRC "" CACHE PATH "Jolt Physics source folder")
if(NOT EXISTS "${JOLT_SRC}/Build/CMakeLists.txt")
	message(FATAL_ERROR "JOLT_SRC does not point at a Jolt Physics checkout: '${JOLT_SRC}'")
endif()

# Jolt's own build options stay at their defaults (single precision, no cross-platform
# determinism mode, AVX2, link-time optimisation). Only the programs this harness does not
# need are switched off.
set(TARGET_UNIT_TESTS OFF CACHE BOOL "" FORCE)
set(TARGET_HELLO_WORLD OFF CACHE BOOL "" FORCE)
set(TARGET_PERFORMANCE_TEST OFF CACHE BOOL "" FORCE)
set(TARGET_SAMPLES OFF CACHE BOOL "" FORCE)
set(TARGET_VIEWER OFF CACHE BOOL "" FORCE)
set(ENABLE_INSTALL OFF CACHE BOOL "" FORCE)

add_subdirectory("${JOLT_SRC}/Build" jolt)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

add_executable(kt_jolt main.cpp)
target_link_libraries(kt_jolt PRIVATE Jolt)
if(MSVC)
	# The same C runtime as the Jolt library (its default is the static one).
	set_property(TARGET kt_jolt PROPERTY MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>")
endif()
