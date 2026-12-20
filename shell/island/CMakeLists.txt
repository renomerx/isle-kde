add_executable(isle-island
  src/main.cpp
  src/backendbridge.cpp
  src/settingsstore.cpp
  src/islandwindow.cpp
  src/screenmanager.cpp
)

target_include_directories(isle-island PRIVATE src)

target_link_libraries(isle-island PRIVATE
  Qt6::Core Qt6::Gui Qt6::Qml Qt6::Quick Qt6::QuickControls2 Qt6::DBus
  LayerShellQt::Interface
)

if(KF6_FOUND)
  target_link_libraries(isle-island PRIVATE
    KF6::CoreAddons KF6::I18n KF6::Notifications)
endif()
if(KWayland_FOUND)
  target_link_libraries(isle-island PRIVATE KWayland::Client)
endif()

# The QML engine loads from the source tree in dev builds and from
# <prefix>/share/isle-kde/qml when installed; resolve at runtime (main.cpp).
target_compile_definitions(isle-island PRIVATE
  ISLE_QML_DIR="${CMAKE_CURRENT_SOURCE_DIR}/qml"
  ISLE_VERSION="${PROJECT_VERSION}"
)

install(TARGETS isle-island RUNTIME DESTINATION bin)
install(DIRECTORY qml/ DESTINATION share/isle-kde/qml)
