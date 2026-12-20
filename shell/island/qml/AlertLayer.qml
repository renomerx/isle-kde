// SPDX-License-Identifier: GPL-3.0-or-later
// Alerts — docs/motion-design.md §5: previews in compact/expanded, banners with
// 4 s hold + 65% leave edge, volume/brightness HUDs, sounds behind settings.
import QtQuick
import QtQuick.Layouts
import "theme"
import "components"

Item {
    id: layer
    width: parent ? parent.width : 400
    height: parent ? parent.height : 400

    property var queue: []

    function show(kind, title, body, value) {
        queue = queue.concat([{ kind: kind, title: title, body: body, value: value,
                               at: Date.now() }])
        while (queue.length > 3)
            queue = queue.slice(1)
        bannerRepeater.model = queue.length
        timer.restart()
    }
    Timer {
        id: timer
        interval: settingsStore.value("alerts.duration_ms") || 4000
        onTriggered: {
            if (queue.length > 0) {
                queue = queue.slice(1)
                bannerRepeater.model = queue.length
            }
        }
    }

    Column {
        anchors.top: parent.top
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: 6

        Repeater {
            id: bannerRepeater
            model: 0
            delegate: Rectangle {
                required property int index
                width: Math.min(layer.width - 24, 380)
                height: visible ? bodyCol.implicitHeight + 20 : 0
                visible: index < layer.queue.length
                radius: 14
                color: Colors.panelBg
                border.color: Colors.strokeStrong
                clip: true

                // leave-edge animation (65% slides out)
                x: leaveEdge.hovered ? width * Motion.bannerOut / 100 : 0
                Behavior on x { NumberAnimation { duration: Motion.reduced ? 0 : Motion.fadeFast } }
                HoverHandler { id: leaveEdge }

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 10
                    spacing: 10
                    Image {
                        Layout.preferredWidth: 28
                        Layout.preferredHeight: 28
                        source: "image://icon/"
                                + (layer.queue[index].kind === "reminder" ? "alarm-symbolic"
                                   : layer.queue[index].kind === "volume" ? "audio-volume-high"
                                   : layer.queue[index].kind === "brightness" ? "display-brightness"
                                   : layer.queue[index].kind === "timer" ? "clock"
                                   : "dialog-information")
                        sourceSize.width: 28; sourceSize.height: 28
                    }
                    ColumnLayout {
                        id: bodyCol
                        Layout.fillWidth: true
                        spacing: 2
                        Text {
                            text: layer.queue[index].title
                            color: Colors.fg
                            font.pixelSize: 13
                            font.bold: true
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                        Text {
                            visible: layer.queue[index].body !== ""
                            text: layer.queue[index].body
                            color: Colors.fgDim
                            font.pixelSize: 12
                            wrapMode: Text.WordWrap
                            maximumLineCount: 2
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                        // volume/brightness HUD bar
                        Rectangle {
                            visible: layer.queue[index].kind === "volume"
                                     || layer.queue[index].kind === "brightness"
                            Layout.fillWidth: true
                            height: 5
                            radius: 2
                            color: Qt.rgba(1, 1, 1, 0.14)
                            Rectangle {
                                width: parent.width * (parseInt(layer.queue[index].value || "0") / 100)
                                height: parent.height
                                radius: 2
                                color: Colors.accent
                                Behavior on width {
                                    NumberAnimation { duration: Motion.reduced ? 0 : Motion.fadeFast }
                                }
                            }
                        }
                    }
                    Text {
                        visible: layer.queue[index].kind === "volume"
                                 || layer.queue[index].kind === "brightness"
                        text: layer.queue[index].value + "%"
                        color: Colors.fgDim
                        font.pixelSize: 12
                    }
                }
            }
        }
    }

    // sounds (settings.alerts.sounds) — KNotifications in C++ is used when
    // built with KF6; here we respect the switch for future sample playback.
    function maybeSound(kind) {
        if (settingsStore.value("alerts.sounds") === true)
            return true
        return false
    }
}
