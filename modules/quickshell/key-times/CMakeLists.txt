# When keys were pressed, as a QML module, KeyTimes, holding the singleton
# KeyTimes and WallTimer, a timer kept to the clock: a plugin, its qmldir
# and its type file, installed where Qt looks for QML modules, so
# Quickshell imports it and qmllint reads its types.
cmake_minimum_required(VERSION 3.21)
project(keytimes LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(Qt6 6.5 REQUIRED COMPONENTS Gui Qml)
# The loop Qt runs its own on, for the source that tells its turns.
find_package(PkgConfig REQUIRED)
pkg_check_modules(GLIB REQUIRED IMPORTED_TARGET glib-2.0)

qt_standard_project_setup(REQUIRES 6.5)

# The plugin is the module's own library, so there's one file to load.
qt_add_qml_module(keytimes
    URI KeyTimes
    VERSION 1.0
    PLUGIN_TARGET keytimes
    OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/KeyTimes
    SOURCES keytimes.h keytimes.cpp walltimer.h walltimer.cpp
)

# Every warning is an error, as the repository's other code is linted.
target_compile_options(keytimes PRIVATE -Wall -Wextra -Wpedantic -Werror)
target_link_libraries(keytimes PRIVATE Qt6::Gui Qt6::Qml PkgConfig::GLIB)

# What it says a press and a held key's repeat were pressed at, and when a
# wall timer ends, run as the module is built (keytimes_test.cpp, and
# walltimer_test.cpp's cases with it), and never installed.
enable_testing()
qt_add_executable(keytimes_test keytimes_test.cpp keytimes.h keytimes.cpp
    walltimer.h walltimer.cpp walltimer_test.h walltimer_test.cpp)
target_compile_options(keytimes_test PRIVATE -Wall -Wextra -Wpedantic -Werror)
target_link_libraries(keytimes_test PRIVATE Qt6::Gui Qt6::Qml PkgConfig::GLIB)
add_test(NAME keytimes_test COMMAND keytimes_test)

install(TARGETS keytimes LIBRARY DESTINATION ${QML_INSTALL_DIR}/KeyTimes)
install(FILES
    ${CMAKE_BINARY_DIR}/KeyTimes/qmldir
    ${CMAKE_BINARY_DIR}/KeyTimes/keytimes.qmltypes
    DESTINATION ${QML_INSTALL_DIR}/KeyTimes
)
