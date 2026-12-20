add_executable(isle-settings
  src/main.cpp
  ../island/src/settingsstore.cpp
)

target_include_directories(isle-settings PRIVATE src ../island/src)

target_link_libraries(isle-settings PRIVATE
  Qt6::Core Qt6::Gui Qt6::Qml Qt6::Quick Qt6::QuickControls2 Qt6::DBus
)

if(KF6_FOUND)
  target_link_libraries(isle-settings PRIVATE KF6::CoreAddons KF6::I18n)
endif()

target_compile_definitions(isle-settings PRIVATE
  ISLE_QML_DIR="${CMAKE_CURRENT_SOURCE_DIR}/qml"
  ISLE_VERSION="${PROJECT_VERSION}"
)

install(TARGETS isle-settings RUNTIME DESTINATION bin)
install(DIRECTORY qml/ DESTINATION share/isle-kde/settings-qml)
