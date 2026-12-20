pragma Singleton
import QtQuick

// Palette — glass/tint/shape from settings.json (docs/configuration.md §2).
QtObject {
    readonly property string look: settingsStore.value("appearance.look") || "glass"
    readonly property real smoke: settingsStore.value("appearance.smoke") !== undefined
                                 ? settingsStore.value("appearance.smoke") : 0.82
    readonly property color tint: settingsStore.value("appearance.tint") || "#1a1c22"
    readonly property color accent: settingsStore.value("appearance.accent") || "#7aa2ff"

    readonly property color glassBg: look === "black" ? "#0b0c0f" : Qt.rgba(tint.r, tint.g, tint.b, smoke)
    readonly property color panelBg: look === "black" ? "#0e0f13" : Qt.rgba(tint.r, tint.g, tint.b, Math.min(1, smoke + 0.08))
    readonly property color fg: "#e8eaf0"
    readonly property color fgDim: Qt.rgba(fg.r, fg.g, fg.b, 0.62)
    readonly property color fgFaint: Qt.rgba(fg.r, fg.g, fg.b, 0.38)
    readonly property color stroke: Qt.rgba(1, 1, 1, 0.10)
    readonly property color strokeStrong: Qt.rgba(1, 1, 1, 0.18)
    readonly property color danger: "#ff6b6b"
    readonly property color ok: "#7ad97a"
    readonly property color warn: "#f0c674"

    readonly property real shadowOpacity: settingsStore.value("appearance.shadow_opacity") !== undefined
                                          ? settingsStore.value("appearance.shadow_opacity") : 0.45
    readonly property int shadowRadius: settingsStore.value("appearance.shadow_radius") !== undefined
                                        ? settingsStore.value("appearance.shadow_radius") : 24
    readonly property bool shadowEnabled: settingsStore.value("appearance.shadow_enabled") !== false
}
