# Kill-test harness for Box3D (docs/ROADMAP.md G2.7). Not part of the engine.
# Built by tools/comparison/build_cpp.bat, which passes BOX3D_SRC: a checkout of
# https://github.com/erincatto/box3d at the release tag v0.1.0.
cmake_minimum_required(VERSION 3.22)
project(kt_box3d LANGUAGES C CXX)

set(BOX3D_SRC "" CACHE PATH "Box3D source folder")
if(NOT EXISTS "${BOX3D_SRC}/CMakeLists.txt")
	message(FATAL_ERROR "BOX3D_SRC does not point at a Box3D checkout: '${BOX3D_SRC}'")
endif()

# Box3D's own build options stay at their defaults (single precision, SIMD on). As a
# sub-project it builds the library only: no samples, no tests, no heavy validation.
add_subdirectory("${BOX3D_SRC}" box3d)

set(CMAKE_C_STANDARD 17)
set(CMAKE_C_STANDARD_REQUIRED ON)

# kt_box3d: the kill tests. contacts_box3d: the times of the contact stage (tools/comparison/contacts).
add_executable(kt_box3d main.c)
add_executable(contacts_box3d contacts.c)
foreach(program kt_box3d contacts_box3d)
	target_link_libraries(${program} PRIVATE box3d)
	if(MSVC)
		# The same C runtime as the Box3D library (it links the static one).
		set_property(TARGET ${program} PROPERTY MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>")
	endif()
endforeach()
