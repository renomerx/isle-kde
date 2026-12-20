// SPDX-License-Identifier: GPL-3.0-or-later
// Compact presentation: the bar — clock + activity signs (docs/motion-design.md §2).
import QtQuick
import QtQuick.Layouts
import "theme"
import "components"

Rectangle {
    id: bar
    color: Colors.glassBg
    radius: settingsStore.value("appearance.shape") === "pill" ? height / 2 : 0
    border.color: Colors.stroke
    border.width: settingsStore.value("appearance.shape") === "pill" ? 1 : 0
    width: Metrics.compactWidth
    height: Metrics.compactHeight

    property bool demoHint: false
    signal enteredBar()
    signal leftBar()
    signal clicked()
    signal hoverPreview(string page)

    HoverHandler {
        onHoveredChanged: hovered ? bar.enteredBar() : bar.leftBar()
    }
    TapHandler { onTapped: bar.clicked() }

    // live data
    property var np: JSON.parse(backend.nowPlaying)
    property var pomo: JSON.parse(backend.pomodoro)
    property var notes: JSON.parse(backend.notifications)

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 12
        anchors.rightMargin: 12
        spacing: 8

        Text {
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
            color: Colors.fg
            font.pixelSize: Metrics.barHeight * 0.42
            font.bold: true
            property bool showSeconds: {
                const s = settingsStore.value("clock.seconds")
                return s === true || (s === "auto" && bar.width >= 170)
            }
            text: {
                const d = new Date()
                let h = d.getHours()
                const m = String(d.getMinutes()).padStart(2, "0")
                const sec = String(d.getSeconds()).padStart(2, "0")
                const h24 = settingsStore.value("clock.format") !== "12h"
                let hh = h24 ? h : (h % 12 === 0 ? 12 : h % 12)
                const suffix = h24 ? "" : (h < 12 ? " AM" : " PM")
                return String(hh) + ":" + m + (showSeconds ? ":" + sec : "") + suffix
            }
        }

        Row {
            spacing: 5
            layoutDirection: Qt.RightToLeft

            // activity signs; hover previews a page (300 ms), pressAndHold enters it
            Repeater {
                model: [
                    { show: notes.length > 0, icon: "notifications", page: "notifications" },
                    { show: bar.pomo.running === true, icon: "clock", page: "timer" },
                    { show: bar.np.available === true && bar.np.status === "Playing",
                      icon: "multimedia-player", page: "music" }
                ]
                delegate: Item {
                    required property var modelData
                    visible: modelData.show
                    width: visible ? 18 : 0
                    height: 18
                    Image {
                        anchors.fill: parent
                        source: "image://icon/" + modelData.icon
                        sourceSize.width: 18; sourceSize.height: 18
                        opacity: 0.85
                    }
                    HoverHandler {
                        onHoveredChanged: if (hovered) bar.hoverPreview(modelData.page)
                    }
                    TapHandler {
                        onTapped: bar.clicked()
                        onLongPressed: bar.hoverPreview(modelData.page)
                    }
                }
            }
        }

        Text {
            visible: bar.demoHint
            text: "demo"
            color: Colors.accent
            font.pixelSize: 10
            font.italic: true
        }
    }
}
