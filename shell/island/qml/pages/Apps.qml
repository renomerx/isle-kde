// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../theme"
import "../components"

// Apps page: screen-time / app usage (AppUsage1; focus-aware).
Item {
    property var items: ({})
    property string range: "today"

    ColumnLayout {
        anchors.fill: parent
        spacing: 8

        RowLayout {
            spacing: 6
            Repeater {
                model: [
                    { key: "today", label: qsTr("Today") },
                    { key: "week", label: qsTr("Week") },
                    { key: "month", label: qsTr("Month") }
                ]
                delegate: CapsuleButton {
                    required property var modelData
                    text: modelData.label
                    bg: range === modelData.key ? Colors.accent : Qt.rgba(1, 1, 1, 0.08)
                    fgColor: range === modelData.key ? "#10131a" : Colors.fg
                    onClicked: {
                        range = modelData.key
                        backend.requestUsage(range)
                    }
                }
            }
            Item { Layout.fillWidth: true }
            CapsuleButton {
                text: qsTr("Clear")
                onClicked: backend.usageClear()
            }
        }

        ListView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 6
            model: (items.apps || []).slice().sort((a, b) => b.ms - a.ms)

            delegate: Rectangle {
                required property var modelData
                width: ListView.view.width
                height: 52
                radius: 10
                color: Qt.rgba(1, 1, 1, 0.06)
                border.color: Colors.stroke

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 9
                    spacing: 10
                    Text {
                        text: modelData.name || modelData.app_id
                        color: Colors.fg
                        font.pixelSize: 13
                        Layout.preferredWidth: 160
                        elide: Text.ElideRight
                    }
                    Rectangle {
                        Layout.fillWidth: true
                        height: 8
                        radius: 4
                        color: Qt.rgba(1, 1, 1, 0.10)
                        Rectangle {
                            width: parent.width * Math.min(1, modelData.share || 0)
                            height: parent.height
                            radius: 4
                            color: Colors.accent
                        }
                    }
                    Text {
                        text: {
                            const m = Math.round(modelData.ms / 60000)
                            return m >= 60 ? Math.floor(m / 60) + " h " + (m % 60) + " min" : m + " min"
                        }
                        color: Colors.fgDim
                        font.pixelSize: 11
                        Layout.preferredWidth: 68
                        horizontalAlignment: Text.AlignRight
                    }
                }
            }
        }
    }

    Connections {
        target: backend
        function onUsageReady(json) {
            items = JSON.parse(json)
        }
    }

    Component.onCompleted: backend.requestUsage(range)
}
