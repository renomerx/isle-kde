// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../theme"
import "../components"

// Devices page: Bluetooth headphones with battery (BlueZ via isled) + volume.
Item {
    property var sys: JSON.parse(backend.system)
    property var vol: JSON.parse(backend.volume)
    property var bri: JSON.parse(backend.brightness)

    ColumnLayout {
        anchors.fill: parent
        spacing: 10

        Text {
            text: qsTr("Bluetooth")
            color: Colors.fgDim
            font.pixelSize: 12
        }

        ListView {
            Layout.fillWidth: true
            Layout.preferredHeight: contentHeight
            clip: true
            spacing: 8
            model: sys.bluetooth || []

            delegate: Rectangle {
                required property var modelData
                width: ListView.view.width
                height: 56
                radius: 12
                color: Qt.rgba(1, 1, 1, 0.06)
                border.color: Colors.stroke

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 10
                    spacing: 10
                    Image {
                        source: "image://icon/" + (modelData.icon || "audio-headphones")
                        sourceSize.width: 24; sourceSize.height: 24
                    }
                    Text {
                        text: modelData.name
                        color: Colors.fg
                        font.pixelSize: 13
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                    }
                    Text {
                        text: modelData.battery !== undefined && modelData.battery !== null
                              ? modelData.battery + "%" : qsTr("battery n/a")
                        color: modelData.battery !== undefined && modelData.battery !== null ? Colors.fgDim : Colors.fgFaint
                        font.pixelSize: 12
                    }
                    Rectangle {
                        width: 10; height: 10; radius: 5
                        color: modelData.connected ? Colors.ok : Colors.fgFaint
                    }
                }
            }
        }

        Text {
            visible: (sys.bluetooth || []).length === 0
            text: qsTr("No Bluetooth devices known.")
            color: Colors.fgFaint
            font.pixelSize: 12
        }

        Text {
            text: qsTr("Audio & brightness")
            color: Colors.fgDim
            font.pixelSize: 12
            Layout.topMargin: 8
        }

        RowLayout {
            spacing: 10
            Image {
                source: "image://icon/audio-volume-high"
                sourceSize.width: 20; sourceSize.height: 20
            }
            Slider {
                Layout.fillWidth: true
                from: 0; to: 100
                value: vol.percent || 0
                enabled: vol.available === true
                onMoved: backend.volumeSetPercent(Math.round(value))
            }
            Text {
                text: (vol.percent || 0) + "%"
                color: Colors.fg
                font.pixelSize: 12
                Layout.preferredWidth: 44
            }
            CapsuleButton {
                iconName: vol.muted ? "audio-volume-muted" : "audio-volume-high"
                implicitWidth: 34
                enabled: vol.available === true
                onClicked: backend.volumeSetMuted(!vol.muted)
            }
        }
        RowLayout {
            spacing: 10
            Image {
                source: "image://icon/display-brightness"
                sourceSize.width: 20; sourceSize.height: 20
            }
            Slider {
                Layout.fillWidth: true
                from: 1; to: 100   // floor 1% (documented)
                value: bri.percent || 1
                enabled: bri.available === true
                onMoved: backend.brightnessSetPercent(Math.round(value))
            }
            Text {
                text: (bri.percent || 0) + "%"
                color: Colors.fg
                font.pixelSize: 12
                Layout.preferredWidth: 44
            }
        }

        Text {
            text: vol.available === false ? qsTr("Audio control unavailable (pactl missing).")
                 : bri.available === false ? qsTr("Brightness control unavailable (no backlight device).")
                 : ""
            color: Colors.warn
            font.pixelSize: 11
        }

        Item { Layout.fillHeight: true }
    }
}
