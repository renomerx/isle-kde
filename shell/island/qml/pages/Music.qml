// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../theme"
import "../components"

// Music page: transport + metadata (Lyrics.qml is the sibling screen).
Item {
    property var np: JSON.parse(backend.nowPlaying)
    property var players: JSON.parse(backend.players)

    RowLayout {
        anchors.fill: parent
        spacing: 14

        // art / glyph
        Rectangle {
            Layout.preferredWidth: 132
            Layout.preferredHeight: 132
            radius: 12
            color: Qt.rgba(1, 1, 1, 0.08)
            Image {
                anchors.fill: parent
                anchors.margins: np.art_path ? 0 : 26
                source: np.art_path ? ("file://" + np.art_path) : "image://icon/multimedia-player"
                fillMode: Image.PreserveAspectCrop
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 6

            Text {
                text: np.available ? (np.title || qsTr("Unknown title")) : qsTr("Nothing playing")
                color: Colors.fg
                font.pixelSize: 18
                font.bold: true
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
            Text {
                text: np.available ? ((np.artist || "") + (np.album ? " · " + np.album : "")) : ""
                color: Colors.fgDim
                font.pixelSize: 13
                elide: Text.ElideRight
                Layout.fillWidth: true
            }

            // progress + position
            Slider {
                id: seek
                Layout.fillWidth: true
                from: 0
                to: Math.max(1, (np.length_us || 0) / 1000000)
                value: (np.position_us || 0) / 1000000
                enabled: np.can_seek === true
                onMoved: backend.seek(Math.round(value) * 1000000)
            }
            RowLayout {
                Layout.fillWidth: true
                Text {
                    text: fmt((np.position_us || 0) / 1000000)
                    color: Colors.fgDim
                    font.pixelSize: 11
                    function fmt(s) {
                        s = Math.max(0, Math.floor(s))
                        return Math.floor(s / 60) + ":" + String(s % 60).padStart(2, "0")
                    }
                }
                Item { Layout.fillWidth: true }
                Text {
                    text: np.resting ? qsTr("resting · last played") : (np.status || "")
                    color: Colors.fgFaint
                    font.pixelSize: 11
                }
                Item { Layout.fillWidth: true }
                Text {
                    text: fmt((np.length_us || 0) / 1000000)
                    color: Colors.fgDim
                    font.pixelSize: 11
                    function fmt(s) {
                        s = Math.max(0, Math.floor(s))
                        return Math.floor(s / 60) + ":" + String(s % 60).padStart(2, "0")
                    }
                }
            }

            RowLayout {
                spacing: 8
                CapsuleButton {
                    iconName: "media-skip-backward"
                    enabled: np.can_go_previous === true
                    onClicked: backend.previous()
                }
                CapsuleButton {
                    iconName: np.status === "Playing" ? "media-playback-pause" : "media-playback-start"
                    bg: Colors.accent
                    fgColor: "#10131a"
                    enabled: np.can_play_pause === true
                    onClicked: backend.playPause()
                }
                CapsuleButton {
                    iconName: "media-skip-forward"
                    enabled: np.can_go_next === true
                    onClicked: backend.next()
                }
                Item { Layout.fillWidth: true }
                CapsuleButton {
                    text: qsTr("Open player")
                    visible: np.available === true
                    onClicked: backend.raisePlayer()
                }
                CapsuleButton {
                    text: qsTr("Dismiss")
                    visible: np.available === true
                    onClicked: backend.dismissPlayer()
                }
            }

            // player chooser (arbitration)
            RowLayout {
                visible: players.length > 1
                spacing: 6
                Text { text: qsTr("Players:"); color: Colors.fgDim; font.pixelSize: 11 }
                Repeater {
                    model: players
                    delegate: CapsuleButton {
                        required property var modelData
                        text: modelData.name + (modelData.playing ? " ▶" : "")
                        fontSize: 11
                        implicitHeight: 24
                        onClicked: backend.choosePlayer(modelData.name)
                    }
                }
                Item { Layout.fillWidth: true }
            }

            // lyrics / watching controls
            RowLayout {
                spacing: 8
                Switch {
                    text: qsTr("Lyrics")
                    checked: settingsStore.value("media.lyrics") === true
                    onToggled: {
                        settingsStore.update({ "media": { "lyrics": checked } })
                        backend.setLyricsEnabled(checked)
                    }
                }
                Switch {
                    text: qsTr("Watch this player")
                    checked: settingsStore.value("media.watching") === true
                    onToggled: {
                        settingsStore.update({ "media": { "watching": checked } })
                        backend.setWatching(checked)
                    }
                }
                Item { Layout.fillWidth: true }
            }
        }
    }
}
