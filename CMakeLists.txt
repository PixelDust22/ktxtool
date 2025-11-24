# CMakeLists.txt for integrating Khronos KTX-Software using FetchContent

# Set the minimum required CMake version
cmake_minimum_required(VERSION 3.16)

# Define the project name
project(KTX_Project_Integration CXX)

# -----------------------------------------------------------------------------
# 1. Integrate KTX-Software using FetchContent
# FetchContent is preferred for modern dependency management.
# -----------------------------------------------------------------------------
include(FetchContent)

# 1.1. Declare the KTX-Software external project
FetchContent_Declare(
    libktx
    GIT_REPOSITORY    https://github.com/KhronosGroup/KTX-Software.git
    GIT_TAG           v4.4.2
    SOURCE_DIR        lib
)

# 1.2. Download the project and make its targets available
# This step executes the KTX-Software's CMakeLists.txt
FetchContent_MakeAvailable(libktx)

FetchContent_Declare(
    Corrosion
    GIT_REPOSITORY https://github.com/corrosion-rs/corrosion.git
    GIT_TAG v0.6
)
FetchContent_MakeAvailable(Corrosion)
