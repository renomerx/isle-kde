pragma Singleton
import QtQuick

// Presentation geometry — docs/motion-design.md §2 (sizes are binding targets).
QtObject {
    readonly property string sizeMode: settingsStore.value("appearance.size") || "standard"
    readonly property bool hanging: settingsStore.value("appearance.hang") > 0

    readonly property int barHeight: sizeMode === "compact" ? 32 : (sizeMode === "large" ? 36 : 34)
    readonly property int compactWidth: hanging ? (sizeMode === "compact" ? 152 : 176)
                                                : (sizeMode === "compact" ? 140 : 158)
    readonly property int compactHeight: barHeight

    readonly property int peekMaxWidth: sizeMode === "large" ? 560 : 380
    readonly property int peekMaxHeight: sizeMode === "large" ? 440 : 380

    readonly property int expandedWidth: sizeMode === "large" ? 840 : (sizeMode === "compact" ? 600 : 720)
    readonly property int expandedHeight: sizeMode === "large" ? 720 : (sizeMode === "compact" ? 600 : 720)
    readonly property int lyricsHeight: 720

    readonly property int pageIcon: 20
    readonly property int spacing: 12
    readonly property int radiusBar: barHeight / 2
    readonly property int radiusPanel: 22
}
