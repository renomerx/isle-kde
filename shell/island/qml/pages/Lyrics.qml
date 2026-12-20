// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Layouts
import "../theme"
import "../components"

// Lyrics: scrolling sync view (LRCLIB synced / plain / none).
Item {
    property var ly: JSON.parse(backend.lyrics)
    property var np: JSON.parse(backend.nowPlaying)
    property int currentLine: {
        if (!ly.lines || ly.lines.length === 0)
            return -1
        const pos = (np.position_us || 0) / 1000
        let idx = -1
        for (let i = 0; i < ly.lines.length; i++) {
            if (ly.lines[i].time_ms <= pos)
                idx = i
            else
                break
        }
        return idx
    }
    onCurrentLineChanged: if (currentLine >= 0) list.positionViewAtIndex(Math.max(0, currentLine - 2), ListView.Center)

    ColumnLayout {
        anchors.fill: parent
        spacing: 8

        RowLayout {
            Text {
                text: ly.track || np.title || qsTr("Lyrics")
                color: Colors.fg
                font.pixelSize: 15
                font.bold: true
                Layout.fillWidth: true
                elide: Text.ElideRight
            }
            Text {
                text: {
                    switch (ly.status) {
                    case "loading": return qsTr("loading…")
                    case "synced": return qsTr("synced (LRCLIB)")
                    case "plain": return qsTr("plain")
                    case "not_found": return qsTr("not found")
                    case "error": return qsTr("error")
                    case "unavailable": return qsTr("offline")
                    case "off": return qsTr("off")
                    default: return qsTr("no lyrics")
                    }
                }
                color: ly.status === "synced" ? Colors.ok : Colors.fgFaint
                font.pixelSize: 11
            }
        }

        ListView {
            id: list
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 10
            model: ly.lines || []

            delegate: Text {
                required property var modelData
                required property int index
                width: list.width
                text: modelData.text
                color: index === currentLine ? Colors.fg : Colors.fgDim
                opacity: currentLine >= 0 && Math.abs(index - currentLine) > 4 ? 0.45 : 1.0
                font.pixelSize: index === currentLine ? 17 : 14
                font.bold: index === currentLine
                wrapMode: Text.WordWrap
                horizontalAlignment: Text.AlignHCenter
                Behavior on color { NumberAnimation { duration: Motion.reduced ? 0 : Motion.fadeFast } }
                Behavior on font.pixelSize {
                    NumberAnimation { duration: Motion.reduced ? 0 : Motion.fadeFast }
                }
            }

            // gentle follow-scroll is handled above (root onCurrentLineChanged)
            displaced: Transition {
                NumberAnimation { properties: "x,y"; duration: Motion.reduced ? 0 : Motion.pageSlide }
            }
        }
    }
}
