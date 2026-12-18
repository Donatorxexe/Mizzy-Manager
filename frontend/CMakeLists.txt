cmake_minimum_required(VERSION 3.21)

project(MizzyManagerPrototype VERSION 0.2 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)

find_package(Qt6 6.5 REQUIRED COMPONENTS Quick QuickControls2)

qt_standard_project_setup(REQUIRES 6.5)

# Linux Qt builds may protect exported data such as QTimer::staticMetaObject.
# Compile through the GOT (-fPIE alone permits COPY relocations), keep PIE at link.
function(mizzy_linux_qt_executable target)
    if(CMAKE_SYSTEM_NAME STREQUAL "Linux" AND CMAKE_CXX_COMPILER_ID MATCHES "^(GNU|Clang)$")
        target_compile_options(${target} PRIVATE -fPIC)
        target_link_options(${target} PRIVATE -pie "LINKER:-z,text")
    endif()
endfunction()

qt_add_executable(mizzy-manager-ui
    main.cpp
    SystemMonitor.cpp
    SystemMonitor.h
)

mizzy_linux_qt_executable(mizzy-manager-ui)

qt_add_qml_module(mizzy-manager-ui
    URI MizzyManager
    VERSION 1.0
    QML_FILES
        Main.qml
)

target_link_libraries(mizzy-manager-ui
    PRIVATE
        Qt6::Quick
        Qt6::QuickControls2
)

include(CTest)
if(BUILD_TESTING)
    find_package(Qt6 6.5 REQUIRED COMPONENTS Test)
    qt_add_executable(system-monitor-test
        tests/SystemMonitorTest.cpp
        SystemMonitor.cpp
        SystemMonitor.h
    )
    mizzy_linux_qt_executable(system-monitor-test)
    target_include_directories(system-monitor-test PRIVATE ${CMAKE_CURRENT_SOURCE_DIR})
    target_link_libraries(system-monitor-test PRIVATE Qt6::Core Qt6::Test)
    add_test(NAME system-monitor COMMAND system-monitor-test)
endif()
