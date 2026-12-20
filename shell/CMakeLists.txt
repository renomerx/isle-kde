# Isle KDE — Qt 6/QML frontend (isle-island + isle-settings)
# Reference platform: Debian 13 Trixie (Qt 6.8, KDE Frameworks 6.3, layer-shell-qt 6.3)
cmake_minimum_required(VERSION 3.22)
project(isle-kde-shell VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)
set(CMAKE_AUTORCC ON)

if(NOT CMAKE_BUILD_TYPE)
  set(CMAKE_BUILD_TYPE Release)
endif()

find_package(Qt6 6.4 REQUIRED COMPONENTS
  Core Gui Qml Quick QuickControls2 DBus)

# KDE Frameworks 6 — real integrations: about data, i18n, notification sounds.
# Debian ships per-framework CMake packages (no umbrella KF6 config).
find_package(KF6CoreAddons QUIET)
find_package(KF6I18n QUIET)
find_package(KF6Notifications QUIET)
if(KF6CoreAddons_FOUND AND KF6I18n_FOUND AND KF6Notifications_FOUND)
  set(KF6_FOUND TRUE)
  add_compile_definitions(HAVE_KF6=1)
else()
  set(KF6_FOUND FALSE)
  message(STATUS "KF6 not found — building without i18n/sound support (degraded, documented)")
endif()

# layer-shell-qt (KWin wlr-layer-shell surfaces) — REQUIRED on Wayland.
find_package(LayerShellQt REQUIRED)

# KWayland client (KWin blur-behind org_kde_kwin_blur) — optional capability.
find_package(KWayland QUIET COMPONENTS Client)
if(KWayland_FOUND)
  add_compile_definitions(HAVE_KWAYLAND=1)
  message(STATUS "KWayland found — blur-behind enabled")
else()
  message(STATUS "KWayland not found — flat translucency fallback (documented)")
endif()

add_subdirectory(island)
add_subdirectory(settings)

# Debian/CI convenience: `cmake --build . --target package-deb` is provided by
# scripts/package-deb.sh instead (keeps CMake free of packaging logic).
