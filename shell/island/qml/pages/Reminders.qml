// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../theme"
import "../components"

// Reminders page: quick add + due list.
Item {
    property var reminders: JSON.parse(backend.reminders)

    ColumnLayout {
        anchors.fill: parent
        spacing: 8

        RowLayout {
            spacing: 8
            TextField {
                id: remText
                Layout.fillWidth: true
                placeholderText: qsTr("Remind me to…")
                color: Colors.fg
                onAccepted: addBtn.clicked()
            }
            SpinBox {
                id: remDelay
                from: 1; to: 10080           // max 1 week (Reminders1.Add contract)
                value: 15
            }
            Text { text: qsTr("min"); color: Colors.fgDim; font.pixelSize: 12 }
            CapsuleButton {
                id: addBtn
                text: qsTr("Add")
                bg: Colors.accent
                fgColor: "#10131a"
                onClicked: {
                    if (remText.text.trim() !== "") {
                        backend.remindersAdd(remDelay.value * 60000, remText.text.trim())
                        remText.text = ""
                    }
                }
            }
        }

        ListView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 8
            model: reminders

            delegate: Rectangle {
                required property var modelData
                width: ListView.view.width
                height: 52
                radius: 12
                color: Qt.rgba(1, 1, 1, 0.06)
                border.color: Colors.stroke

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 10
                    spacing: 10
                    Image {
                        source: "image://icon/alarm-symbolic"
                        sourceSize.width: 20; sourceSize.height: 20
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1
                        Text {
                            text: modelData.text
                            color: Colors.fg
                            font.pixelSize: 13
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                        Text {
                            text: {
                                const ms = modelData.due_ms - Date.now()
                                if (ms <= 0) return qsTr("due now")
                                const m = Math.round(ms / 60000)
                                return m >= 60 ? qsTr("in %1 h %2 min").arg(Math.floor(m / 60)).arg(m % 60)
                                               : qsTr("in %1 min").arg(m)
                            }
                            color: modelData.due_ms <= Date.now() ? Colors.warn : Colors.fgDim
                            font.pixelSize: 11
                        }
                    }
                    CapsuleButton {
                        text: qsTr("Dismiss")
                        fontSize: 11
                        implicitHeight: 26
                        onClicked: backend.remindersDismiss(modelData.id)
                    }
                }
            }
        }
    }
}
