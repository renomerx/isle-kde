// SPDX-License-Identifier: GPL-3.0-or-later
// Expanded presentation: sidebar + pages + header (docs/motion-design.md §2).
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "theme"
import "components" as Cmp

Item {
    id: expanded
    property string currentPage: "home"
    property bool lyricsVisible: false
    // Self-test reads this to verify pages actually load (Loader.Ready = 1).
    readonly property int pageStatus: pageLoader.status
    signal requestPage(string page)
    signal requestClose()
    signal lyricsToggled(bool on)

    RowLayout {
        anchors.fill: parent
        anchors.margins: 12
        spacing: 12

        // ---- sidebar ------------------------------------------------------
        ColumnLayout {
            Layout.preferredWidth: 132
            Layout.fillHeight: true
            spacing: 8

            Cmp.TabBar {
                id: tabs
                Layout.fillWidth: true
                Layout.fillHeight: true
                current: expanded.currentPage
                onPageChosen: function(page) { expanded.requestPage(page) }
            }

            RowLayout {
                spacing: 6
                // DND toggle
                Cmp.CapsuleButton {
                    iconName: backend.notificationsDnd ? "notifications-disabled" : "notifications"
                    onClicked: {
                        const d = !backend.notificationsDnd
                        backend.setDoNotDisturb(d)
                    }
                    ToolTip.visible: hovered
                    ToolTip.text: qsTr("Do not disturb")
                }
                Cmp.CapsuleButton {
                    iconName: "window-close"
                    onClicked: expanded.requestClose()
                    ToolTip.visible: hovered
                    ToolTip.text: qsTr("Close")
                }
            }
        }

        // ---- header + page -----------------------------------------------
        ColumnLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 8

            RowLayout {
                Layout.fillWidth: true
                Text {
                    text: {
                        switch (expanded.currentPage) {
                        case "music": return qsTr("Music")
                        case "notifications": return qsTr("Notifications")
                        case "timer": return qsTr("Timer")
                        case "reminders": return qsTr("Reminders")
                        case "clipboard": return qsTr("Clipboard")
                        case "shelf": return qsTr("Shelf")
                        case "calendar": return qsTr("Calendar")
                        case "devices": return qsTr("Devices")
                        case "system": return qsTr("System")
                        case "apps": return qsTr("Apps")
                        default: return qsTr("Home")
                        }
                    }
                    color: Colors.fg
                    font.pixelSize: 16
                    font.bold: true
                    Layout.fillWidth: true
                }
                Cmp.CapsuleButton {
                    visible: expanded.currentPage === "music"
                    text: expanded.lyricsVisible ? qsTr("Hide lyrics") : qsTr("Show lyrics")
                    onClicked: {
                        expanded.lyricsVisible = !expanded.lyricsVisible
                        expanded.lyricsToggled(expanded.lyricsVisible)
                    }
                }
                Text {
                    text: new Date().toLocaleString(Qt.locale(), "dddd, d MMMM · HH:mm")
                    color: Colors.fgDim
                    font.pixelSize: 12
                }
            }

            // page slide-in (48px, 260 ms; reduce-animations jumps to end)
            Item {
                id: pageHost
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true

                Loader {
                    id: pageLoader
                    anchors.fill: parent
                    source: {
                        if (expanded.currentPage === "music" && expanded.lyricsVisible)
                            return "pages/Lyrics.qml"
                        return "pages/" + expanded.currentPage.charAt(0).toUpperCase()
                               + expanded.currentPage.slice(1) + ".qml"
                    }
                    onLoaded: {
                        if (Motion.reduced)
                            return
                        enterAnim.restart()
                    }
                }
                NumberAnimation {
                    id: enterAnim
                    target: pageLoader
                    property: "x"
                    from: -Motion.pageSlideDistance
                    to: 0
                    duration: Motion.pageSlide
                    easing.type: Easing.OutCubic
                }
            }
        }
    }
}
