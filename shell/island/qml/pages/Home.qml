// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Layouts
import "../theme"
import "../components"

// Home page: today's cards (docs/motion-design.md §2).
Item {
    property var pomo: JSON.parse(backend.pomodoro)
    property var todos: JSON.parse(backend.todo)
    property var events: JSON.parse(backend.calendar)
    property var reminders: JSON.parse(backend.reminders)
    property var np: JSON.parse(backend.nowPlaying)

    ColumnLayout {
        anchors.fill: parent
        spacing: 10

        Text {
            text: new Date().toLocaleString(Qt.locale(), "dddd, d MMMM yyyy")
            color: Colors.fgDim
            font.pixelSize: 13
        }

        // greeting + focus summary
        Text {
            text: {
                const done = todos.filter(t => t.done).length
                return qsTr("%1 of %2 tasks done · %3 events today")
                    .arg(done).arg(todos.length).arg(events.length)
            }
            color: Colors.fg
            font.pixelSize: 15
            Layout.fillWidth: true
        }

        GridLayout {
            columns: 2
            columnSpacing: 10
            rowSpacing: 10
            Layout.fillWidth: true
            Layout.fillHeight: true

            Repeater {
                model: (settingsStore.value("pages.home_cards") || ["notifications", "timer", "reminders", "calendar"])
                delegate: Rectangle {
                    required property string modelData
                    Layout.fillWidth: true
                    Layout.preferredHeight: 110
                    radius: 14
                    color: Qt.rgba(1, 1, 1, 0.06)
                    border.color: Colors.stroke

                    ColumnLayout {
                        anchors.fill: parent
                        anchors.margins: 10
                        spacing: 4
                        RowLayout {
                            Image {
                                source: "image://icon/"
                                        + (modelData === "timer" ? "clock"
                                           : modelData === "reminders" ? "alarm-symbolic"
                                           : modelData === "calendar" ? "view-calendar" : "notifications")
                                sourceSize.width: Metrics.pageIcon
                                sourceSize.height: Metrics.pageIcon
                            }
                            Text {
                                text: modelData === "timer" ? qsTr("Timer")
                                    : modelData === "reminders" ? qsTr("Reminders")
                                    : modelData === "calendar" ? qsTr("Calendar")
                                    : qsTr("Notifications")
                                color: Colors.fgDim
                                font.pixelSize: 12
                            }
                            Item { Layout.fillWidth: true }
                            Text {
                                text: modelData === "timer"
                                      ? (pomo.running ? Math.floor(pomo.remaining_ms / 60000) + " min" : "—")
                                    : modelData === "reminders" ? reminders.length
                                    : modelData === "calendar" ? events.length
                                    : JSON.parse(backend.notifications).length
                                color: Colors.fg
                                font.pixelSize: 16
                                font.bold: true
                            }
                        }
                        Text {
                            Layout.fillWidth: true
                            color: Colors.fgDim
                            font.pixelSize: 11
                            elide: Text.ElideRight
                            text: modelData === "timer" && pomo.running
                                  ? pomo.phase + " · " + Math.floor(pomo.remaining_ms / 1000) + "s"
                                : modelData === "reminders" && reminders.length > 0
                                  ? reminders[0].text
                                : modelData === "calendar" && events.length > 0
                                  ? (events[0].start || "") + " " + events[0].title
                                : ""
                        }
                        Item { Layout.fillHeight: true }
                        CapsuleButton {
                            text: qsTr("Open")
                            fontSize: 11
                            implicitHeight: 26
                            onClicked: Window.window.openRequested(modelData)
                        }
                    }
                }
            }
        }
    }
}
