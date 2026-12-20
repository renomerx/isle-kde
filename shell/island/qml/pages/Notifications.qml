// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../theme"
import "../components"

// Notifications page: mirrored history (BecomeMonitor) + actions.
Item {
    property var notes: JSON.parse(backend.notifications)
    property bool dnd: backend.notificationsDnd

    ColumnLayout {
        anchors.fill: parent
        spacing: 8

        RowLayout {
            Text {
                text: qsTr("Notifications")
                color: Colors.fg
                font.pixelSize: 15
                font.bold: true
                Layout.fillWidth: true
            }
            CapsuleButton {
                text: dnd ? qsTr("DND on") : qsTr("Do not disturb")
                bg: dnd ? Colors.accent : Qt.rgba(1, 1, 1, 0.08)
                onClicked: backend.setDoNotDisturb(!dnd)
            }
            CapsuleButton {
                text: qsTr("Mark all read")
                onClicked: backend.notifyMarkAllRead()
            }
            CapsuleButton {
                text: qsTr("Clear")
                onClicked: backend.notifyClear()
            }
        }

        Text {
            visible: notes.length === 0
            text: qsTr("No notifications yet.")
            color: Colors.fgFaint
            font.pixelSize: 12
        }

        ListView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 8
            model: notes

            delegate: Rectangle {
                required property var modelData
                width: ListView.view.width
                height: col.implicitHeight + 18
                radius: 12
                color: modelData.read ? Qt.rgba(1, 1, 1, 0.04) : Qt.rgba(1, 1, 1, 0.08)
                border.color: Colors.stroke

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 9
                    spacing: 10
                    Image {
                        source: "image://icon/" + (modelData.app_icon || "dialog-information")
                        sourceSize.width: 28; sourceSize.height: 28
                        Layout.preferredWidth: 28; Layout.preferredHeight: 28
                    }
                    ColumnLayout {
                        id: col
                        Layout.fillWidth: true
                        spacing: 2
                        RowLayout {
                            Text {
                                text: modelData.summary || ""
                                color: Colors.fg
                                font.pixelSize: 13
                                font.bold: true
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                            Text {
                                text: modelData.app || ""
                                color: Colors.fgFaint
                                font.pixelSize: 10
                            }
                        }
                        Text {
                            visible: (modelData.body || "") !== ""
                            text: modelData.body
                            color: Colors.fgDim
                            font.pixelSize: 12
                            wrapMode: Text.WordWrap
                            maximumLineCount: 3
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                        RowLayout {
                            visible: (modelData.actions || []).length > 0
                            spacing: 6
                            Repeater {
                                model: modelData.actions || []
                                delegate: CapsuleButton {
                                    required property string modelData
                                    text: modelData
                                    fontSize: 11
                                    implicitHeight: 24
                                }
                            }
                        }
                    }
                    CapsuleButton {
                        iconName: "window-close"
                        implicitWidth: 30
                        onClicked: backend.notifyDismiss(modelData.id)
                    }
                }
            }
        }
    }
}
