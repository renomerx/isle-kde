// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../theme"
import "../components"

// System page: live samples (System1.Samples on demand) + battery/network state.
Item {
    property var sys: JSON.parse(backend.system)
    property var samples: ({})
    property bool fresh: false

    ColumnLayout {
        anchors.fill: parent
        spacing: 10

        RowLayout {
            Text {
                text: qsTr("System")
                color: Colors.fg
                font.pixelSize: 15
                font.bold: true
                Layout.fillWidth: true
            }
            Switch {
                text: qsTr("Live monitor")
                checked: settingsStore.value("system_monitor.enabled") === true
                onToggled: {
                    settingsStore.update({ "system_monitor": { "enabled": checked } })
                    if (checked)
                        pollTimer.start()
                    else
                        pollTimer.stop()
                }
            }
        }

        // battery / network / camera cards
        RowLayout {
            spacing: 10
            Repeater {
                model: [
                    { icon: "battery", label: qsTr("Battery"),
                      value: sys.battery ? (sys.battery.percent + "%" + (sys.battery.charging ? " ⚡" : "")) : qsTr("n/a") },
                    { icon: "network-wireless", label: qsTr("Network"),
                      value: sys.network && sys.network.connected ? (sys.network.name || sys.network.connection || qsTr("connected")) : qsTr("offline") },
                    { icon: "camera-web", label: qsTr("Camera"),
                      value: sys.camera_in_use ? qsTr("in use") : qsTr("idle") }
                ]
                delegate: Rectangle {
                    required property var modelData
                    Layout.fillWidth: true
                    height: 64
                    radius: 12
                    color: Qt.rgba(1, 1, 1, 0.06)
                    border.color: Colors.stroke
                    RowLayout {
                        anchors.fill: parent
                        anchors.margins: 10
                        spacing: 8
                        Image {
                            source: "image://icon/" + modelData.icon
                            sourceSize.width: 22; sourceSize.height: 22
                        }
                        Column {
                            Text { text: modelData.label; color: Colors.fgFaint; font.pixelSize: 10 }
                            Text { text: modelData.value; color: Colors.fg; font.pixelSize: 13 }
                        }
                    }
                }
            }
        }

        // sampling rows (CPU/RAM/GPU/NET) — shown only while page is open
        ColumnLayout {
            visible: settingsStore.value("system_monitor.enabled") === true
            spacing: 8
            Repeater {
                model: [
                    { key: "cpu_percent", label: qsTr("CPU"), suffix: "%" },
                    { key: "ram_used_mb", label: qsTr("RAM"), suffix: " MB" },
                    { key: "gpu_percent", label: qsTr("GPU"), suffix: "%" },
                    { key: "net_rx_bps", label: qsTr("Down"), suffix: " B/s" },
                    { key: "net_tx_bps", label: qsTr("Up"), suffix: " B/s" }
                ]
                delegate: RowLayout {
                    required property var modelData
                    spacing: 8
                    Text {
                        text: modelData.label
                        color: Colors.fgDim
                        font.pixelSize: 11
                        Layout.preferredWidth: 44
                    }
                    Rectangle {
                        Layout.fillWidth: true
                        height: 6
                        radius: 3
                        color: Qt.rgba(1, 1, 1, 0.12)
                        Rectangle {
                            width: parent.width * Math.min(1, (samples[modelData.key] || 0)
                                / (modelData.key.startsWith("net") ? 12500000 : 100))
                            height: parent.height
                            radius: 3
                            color: Colors.accent
                            Behavior on width { NumberAnimation { duration: 250 } }
                        }
                    }
                    Text {
                        text: (samples[modelData.key] !== undefined ? samples[modelData.key] : "—")
                              + modelData.suffix
                        color: Colors.fg
                        font.pixelSize: 11
                        Layout.preferredWidth: 86
                        horizontalAlignment: Text.AlignRight
                    }
                }
            }
            Text {
                text: fresh ? qsTr("samples update %1× per second (page open only)")
                              .arg(Math.round(1000 / (settingsStore.value("system_monitor.interval_seconds") * 1000 || 2000)))
                            : qsTr("sampling idle outside this page")
                color: Colors.fgFaint
                font.pixelSize: 10
            }
        }

        Item { Layout.fillHeight: true }

        RowLayout {
            CapsuleButton {
                text: qsTr("Open Plasma notification settings")
                onClicked: Qt.openUrlExternally("systemsettings://kcm_notifications")
            }
            Item { Layout.fillWidth: true }
            Text {
                text: backend.demo ? qsTr("demo mode — simulated readings") : ""
                color: Colors.accent
                font.pixelSize: 10
                font.italic: true
            }
        }
    }

    Timer {
        id: pollTimer
        interval: Math.max(1, settingsStore.value("system_monitor.interval_seconds") || 2) * 1000
        repeat: true
        running: settingsStore.value("system_monitor.enabled") === true
        onTriggered: backend.requestSamples()
    }

    Connections {
        target: backend
        function onSamplesReady(json) {
            samples = JSON.parse(json)
            fresh = true
        }
    }

    Component.onCompleted: if (settingsStore.value("system_monitor.enabled") === true) backend.requestSamples()
}
