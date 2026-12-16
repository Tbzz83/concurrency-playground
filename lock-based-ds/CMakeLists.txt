cmake_minimum_required(VERSION 3.20)
project(lock_based_concurrent_data_structures LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

if(NOT CMAKE_BUILD_TYPE AND NOT CMAKE_CONFIGURATION_TYPES)
  set(CMAKE_BUILD_TYPE RelWithDebInfo CACHE STRING "Build type" FORCE)
endif()

option(ENABLE_TSAN "Build with ThreadSanitizer" OFF)

find_package(Threads REQUIRED)

file(GLOB SOURCES CONFIGURE_DEPENDS src/*.cpp)
add_executable(lock-based-ds ${SOURCES})
target_include_directories(lock-based-ds PRIVATE include)
target_link_libraries(lock-based-ds PRIVATE Threads::Threads)
target_compile_options(lock-based-ds PRIVATE -Wall -Wextra -Wpedantic)

if(ENABLE_TSAN)
  target_compile_options(lock-based-ds PRIVATE -fsanitize=thread -fno-omit-frame-pointer)
  target_link_options(lock-based-ds PRIVATE -fsanitize=thread)
endif()
