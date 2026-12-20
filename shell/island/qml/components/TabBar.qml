// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Controls
import "../theme"

// Sidebar tab bar for the Expanded presentation (pages/§docs/motion-design.md §2).
ListView {
    id: tabs
    property string current: "home"
    signal pageChosen(string page)
    orientation: ListView.Vertical
    spacing: 2
    clip: true
    interactive: contentHeight > height

    model: ListModel {
        ListElement { page: "home"; label: "Home"; icon: "go-home" }
        ListElement { page: "music"; label: "Music"; icon: "multimedia-player" }
        ListElement { page: "notifications"; label: "Notifications"; icon: "notifications" }
        ListElement { page: "timer"; label: "Timer"; icon: "clock" }
        ListElement { page: "reminders"; label: "Reminders"; icon: "alarm-symbolic" }
        ListElement { page: "clipboard"; label: "Clipboard"; icon: "edit-paste" }
        ListElement { page: "shelf"; label: "Shelf"; icon: "download" }
        ListElement { page: "calendar"; label: "Calendar"; icon: "view-calendar" }
        ListElement { page: "devices"; label: "Devices"; icon: "preferences-system-bluetooth" }
        ListElement { page: "system"; label: "System"; icon: "computer" }
        ListElement { page: "apps"; label: "Apps"; icon: "view-list-details" }
    }

    // module visibility from settings.pages.enabled
    property var enabledMap: settingsStore.value("pages.enabled") || ({})
    delegate: Item {
        required property string page
        required property string label
        required property string icon
        width: tabs.width
        height: visible ? 36 : 0
        visible: tabs.enabledMap[page] !== false

        Rectangle {
            anchors.fill: parent
            radius: 10
            color: tabs.current === page ? Qt.rgba(1, 1, 1, 0.14)
                   : hover.hovered ? Qt.rgba(1, 1, 1, 0.08) : "transparent"
            Behavior on color { NumberAnimation { duration: Motion.reduced ? 0 : Motion.fadeFast } }
            Row {
                anchors.centerIn: parent
                spacing: 9
                Image {
                    source: "image://icon/" + icon
                    sourceSize.width: Metrics.pageIcon
                    sourceSize.height: Metrics.pageIcon
                    anchors.verticalCenter: parent.verticalCenter
                }
                Text {
                    text: label
                    color: tabs.current === page ? Colors.fg : Colors.fgDim
                    font.pixelSize: 13
                    anchors.verticalCenter: parent.verticalCenter
                }
            }
            HoverHandler { id: hover }
            TapHandler {
                onTapped: tabs.pageChosen(page)
                onLongPressed: tabs.pageChosen(page) // keyboard/switch-screen action set
            }
        }
    }
}
