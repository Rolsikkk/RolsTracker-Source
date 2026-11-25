cmake_minimum_required(VERSION 3.20)
project(RolsTracker CXX C)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

include_directories(${CMAKE_CURRENT_SOURCE_DIR}/include)

add_subdirectory(third_party/ftxui)

# 1. C++ Engine Target
add_executable(RolsTracker_cpp src/main.cpp app.rc)
target_link_libraries(RolsTracker_cpp PRIVATE ftxui::screen ftxui::dom ftxui::component winhttp ws2_32 crypt32 ncrypt bcrypt ole32 uuid shell32)

if(WIN32)
    target_link_options(RolsTracker_cpp PRIVATE -static -static-libgcc -static-libstdc++)
endif()

add_custom_command(TARGET RolsTracker_cpp POST_BUILD
    COMMAND ${CMAKE_COMMAND} -E copy "$<TARGET_FILE:RolsTracker_cpp>" "${CMAKE_CURRENT_SOURCE_DIR}/RolsTracker_cpp.exe"
    COMMENT "Syncing RolsTracker_cpp.exe to project root"
)

# 2. Launcher Target (Interactive version selector)
add_executable(RolsTracker src/launcher.cpp app.rc)
target_link_libraries(RolsTracker PRIVATE shell32 winhttp)

if(WIN32)
    target_link_options(RolsTracker PRIVATE -static -static-libgcc -static-libstdc++)
endif()

add_custom_command(TARGET RolsTracker POST_BUILD
    COMMAND ${CMAKE_COMMAND} -E copy "$<TARGET_FILE:RolsTracker>" "${CMAKE_CURRENT_SOURCE_DIR}/RolsTracker.exe"
    COMMAND ${CMAKE_COMMAND} -E copy "$<TARGET_FILE:RolsTracker>" "${CMAKE_CURRENT_SOURCE_DIR}/RolsTraker.exe"
    COMMENT "Syncing RolsTracker.exe and RolsTraker.exe to project root"
)
