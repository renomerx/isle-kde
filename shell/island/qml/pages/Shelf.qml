// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../theme"
import "../components"

// Shelf page: parked files (up to 6, sizes shown; Clear + Refresh + remove).
Item {
    property var items: JSON.parse(backend.shelf)

    ColumnLayout {
        anchors.fill: parent
        spacing: 8

        RowLayout {
            Text {
                text: qsTr("Shelf — %1 / 6").arg(items.length)
                color: Colors.fg
                font.pixelSize: 15
                font.bold: true
                Layout.fillWidth: true
            }
            CapsuleButton {
                text: qsTr("Add files…")
                onClicked: {
                    // drop target / file dialog lives in the settings app; here we
                    // accept URI drops (drag-and-drop integration, no fake dialog)
                    dropHint.visible = true
                }
            }
            CapsuleButton {
                text: qsTr("Refresh")
                onClicked: backend.shelfRefresh()
            }
            CapsuleButton {
                text: qsTr("Clear")
                onClicked: backend.shelfClear()
            }
        }

        Text {
            id: dropHint
            visible: false
            text: qsTr("Drop files anywhere on the island to shelve them.")
            color: Colors.fgDim
            font.pixelSize: 11
        }

        DropArea {
            Layout.fillWidth: true
            Layout.fillHeight: true
            onDropped: function(drop) {
                const uris = []
                for (let i = 0; i < drop.urls.length; i++)
                    uris.push(drop.urls[i].toString())
                if (uris.length > 0)
                    backend.shelfAdd(uris)
            }

            ListView {
                anchors.fill: parent
                clip: true
                spacing: 6
                model: items

                delegate: Rectangle {
                    required property var modelData
                    width: ListView.view.width
                    height: 54
                    radius: 10
                    color: Qt.rgba(1, 1, 1, 0.06)
                    border.color: Colors.stroke

                    RowLayout {
                        anchors.fill: parent
                        anchors.margins: 8
                        spacing: 8
                        Image {
                            source: "image://icon/package-x-generic"
                            sourceSize.width: 22; sourceSize.height: 22
                        }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 1
                            Text {
                                text: modelData.name
                                color: Colors.fg
                                font.pixelSize: 13
                                elide: Text.ElideMiddle
                                Layout.fillWidth: true
                            }
                            Text {
                                text: modelData.uri
                                color: Colors.fgFaint
                                font.pixelSize: 10
                                elide: Text.ElideMiddle
                                Layout.fillWidth: true
                            }
                        }
                        CapsuleButton {
                            iconName: "document-open"
                            implicitWidth: 30
                            ToolTip.visible: hovered
                            ToolTip.text: modelData.uri
                        }
                        CapsuleButton {
                            iconName: "edit-delete"
                            implicitWidth: 30
                            onClicked: backend.shelfRemove(modelData.uri)
                        }
                    }
                }
            }
        }
    }
}
