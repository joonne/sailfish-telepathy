cmake_minimum_required(VERSION 3.10)
project(sailfish-share-signal CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_AUTOMOC ON)

find_package(Qt5 REQUIRED COMPONENTS Core Test)
find_package(PkgConfig REQUIRED)
pkg_check_modules(TRANSFERENGINE REQUIRED IMPORTED_TARGET nemotransferengine-qt5)
pkg_check_modules(ACCOUNTS REQUIRED IMPORTED_TARGET accounts-qt5)

# Which accounts offer a share method: pure, and tested.
add_library(signalshare-methods STATIC src/methods.cpp)
target_include_directories(signalshare-methods PUBLIC src)
target_link_libraries(signalshare-methods PUBLIC Qt5::Core PkgConfig::TRANSFERENGINE)
set_property(TARGET signalshare-methods PROPERTY POSITION_INDEPENDENT_CODE ON)

add_library(signalshareplugin MODULE src/signalshareplugin.cpp)
target_link_libraries(signalshareplugin PRIVATE signalshare-methods PkgConfig::ACCOUNTS)

install(TARGETS signalshareplugin DESTINATION lib64/nemo-transferengine/plugins/sharing)
install(FILES qml/SignalShare.qml qml/SignalShare.js
        DESTINATION share/nemo-transferengine/plugins/sharing)

enable_testing()
add_executable(tst_methods tests/tst_methods.cpp)
target_link_libraries(tst_methods PRIVATE signalshare-methods Qt5::Test)
add_test(NAME methods COMMAND tst_methods)
