// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../theme"
import "../components"

// Calendar page: day list + natural-language add (Calendar1.Add parses).
Item {
    property var events: JSON.parse(backend.calendar)
    property string addDate: new Date().toISOString().slice(0, 10)

    ColumnLayout {
        anchors.fill: parent
        spacing: 8

        RowLayout {
            spacing: 8
            TextField {
                id: eventText
                Layout.fillWidth: true
                placeholderText: qsTr("e.g. “coffee with Ari tomorrow 5 pm” — date field prefills if omitted")
                color: Colors.fg
                onAccepted: addBtn.clicked()
            }
            TextField {
                id: dateField
                Layout.preferredWidth: 110
                text: addDate
                color: Colors.fg
                ToolTip.visible: hovered
                ToolTip.text: qsTr("YYYY-MM-DD (or leave the text to carry its own date)")
            }
            CapsuleButton {
                id: addBtn
                text: qsTr("Add")
                bg: Colors.accent
                fgColor: "#10131a"
                onClicked: {
                    const t = eventText.text.trim()
                    if (t === "")
                        return
                    backend.calendarAdd(dateField.text, t)
                    eventText.text = ""
                }
            }
        }

        ListView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 8
            model: events

            delegate: Rectangle {
                required property var modelData
                width: ListView.view.width
                height: 58
                radius: 12
                color: Qt.rgba(1, 1, 1, 0.06)
                border.color: Colors.stroke

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 9
                    spacing: 10
                    Rectangle {
                        width: 4
                        Layout.fillHeight: true
                        Layout.topMargin: 6
                        Layout.bottomMargin: 6
                        radius: 2
                        color: modelData.color || Colors.accent
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1
                        Text {
                            text: modelData.title
                            color: Colors.fg
                            font.pixelSize: 13
                            font.bold: true
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                        Text {
                            text: modelData.date + (modelData.start ? " · " + modelData.start : "")
                                    + (modelData.end ? "–" + modelData.end : "")
                            color: Colors.fgDim
                            font.pixelSize: 11
                        }
                    }
                    CapsuleButton {
                        iconName: "edit-delete"
                        implicitWidth: 30
                        onClicked: backend.calendarRemove(modelData.id)
                    }
                }
            }
        }
    }
}
