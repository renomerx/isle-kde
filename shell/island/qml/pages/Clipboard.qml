// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../theme"
import "../components"

// Clipboard page: Klipper-backed history (id, kind, preview, ts, pinned).
Item {
    property var clips: JSON.parse(backend.clipboard)
    property string query: ""

    ColumnLayout {
        anchors.fill: parent
        spacing: 8

        RowLayout {
            spacing: 8
            TextField {
                id: search
                Layout.fillWidth: true
                placeholderText: qsTr("Search clipboard…")
                color: Colors.fg
                onTextChanged: query = text
            }
            CapsuleButton {
                text: qsTr("Clear unpinned")
                onClicked: backend.clipboardClear()
            }
        }

        ListView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 6
            model: clips.filter(c => query === ""
                                || (c.preview || "").toLowerCase().includes(query.toLowerCase()))

            delegate: Rectangle {
                required property var modelData
                width: ListView.view.width
                height: 56
                radius: 10
                color: modelData.pinned ? Qt.rgba(0.48, 0.63, 1, 0.14) : Qt.rgba(1, 1, 1, 0.06)
                border.color: modelData.pinned ? Colors.accent : Colors.stroke

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 8
                    spacing: 8
                    Image {
                        source: "image://icon/"
                                + (modelData.kind === "image" ? "image-x-generic"
                                   : modelData.kind === "files" ? "system-file-manager" : "text-plain")
                        sourceSize.width: 20; sourceSize.height: 20
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1
                        Text {
                            text: modelData.preview || qsTr("(empty)")
                            color: Colors.fg
                            font.pixelSize: 12
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                        Text {
                            text: (modelData.app_id || "") + " · " + new Date(modelData.at_ms * 1000).toLocaleTimeString(Qt.locale(), "HH:mm")
                            color: Colors.fgFaint
                            font.pixelSize: 10
                        }
                    }
                    CapsuleButton {
                        iconName: modelData.pinned ? "pin" : "window-pin"
                        implicitWidth: 30
                        onClicked: backend.clipboardSetPinned(modelData.id, !modelData.pinned)
                    }
                    CapsuleButton {
                        text: qsTr("Paste")
                        fontSize: 11
                        implicitHeight: 26
                        bg: Colors.accent
                        fgColor: "#10131a"
                        onClicked: backend.clipboardPaste(modelData.id)
                    }
                    CapsuleButton {
                        iconName: "edit-delete"
                        implicitWidth: 30
                        onClicked: backend.clipboardRemove(modelData.id)
                    }
                }
            }
        }
    }
}
