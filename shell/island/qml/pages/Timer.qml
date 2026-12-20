// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../theme"
import "../components"

// Timer page: Pomodoro (isle-core logic, D-Bus State drives the view).
Item {
    property var pomo: JSON.parse(backend.pomodoro)
    property int totalMs: pomo.duration_ms || 1

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        Item {
            Layout.fillWidth: true
            Layout.preferredHeight: 220

            Ring {
                anchors.centerIn: parent
                width: 200
                height: 200
                progress: 1 - (pomo.remaining_ms || 0) / totalMs
                fg: pomo.phase === "focus" ? Colors.accent : Colors.ok
            }
            Column {
                anchors.centerIn: parent
                spacing: 4
                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: {
                        const s = Math.max(0, Math.ceil((pomo.remaining_ms || 0) / 1000))
                        return Math.floor(s / 60) + ":" + String(s % 60).padStart(2, "0")
                    }
                    color: Colors.fg
                    font.pixelSize: 34
                    font.bold: true
                }
                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: pomo.phase === "idle" ? qsTr("Ready")
                        : pomo.running ? pomo.phase : qsTr("paused")
                    color: Colors.fgDim
                    font.pixelSize: 12
                }
            }
        }

        RowLayout {
            Layout.alignment: Qt.AlignHCenter
            spacing: 8
            CapsuleButton {
                text: pomo.running ? qsTr("Pause") : (pomo.phase === "idle" ? qsTr("Start") : qsTr("Resume"))
                bg: Colors.accent
                fgColor: "#10131a"
                onClicked: pomo.running ? backend.pomodoroPause() : backend.pomodoroStart()
            }
            CapsuleButton {
                text: qsTr("Skip phase")
                onClicked: backend.pomodoroSkip()
            }
            CapsuleButton {
                text: qsTr("Stop")
                onClicked: backend.pomodoroStop()
            }
        }

        RowLayout {
            Layout.alignment: Qt.AlignHCenter
            spacing: 16
            Text {
                text: qsTr("Today: %1 sessions · %2 min focus")
                    .arg(pomo.today_sessions || 0)
                    .arg(Math.round((pomo.today_focus_ms || 0) / 60000))
                color: Colors.fgDim
                font.pixelSize: 12
            }
            Text {
                text: qsTr("Until long break: %1").arg((settingsStore.value("timer.sessions_before_long_break") || 4) - (pomo.completed_sessions || 0))
                color: Colors.fgFaint
                font.pixelSize: 12
            }
        }

        // config (Pomodoro1.SetConfig + settings mirror)
        RowLayout {
            Layout.alignment: Qt.AlignHCenter
            spacing: 10
            SpinBox {
                id: focusMin
                from: 1; to: 120
                value: settingsStore.value("timer.focus_minutes") || 25
                onValueModified: {
                    settingsStore.update({ "timer": { "focus_minutes": value } })
                    pushConfig()
                }
            }
            Text { text: qsTr("focus"); color: Colors.fgDim; font.pixelSize: 12 }
            SpinBox {
                id: breakMin
                from: 1; to: 60
                value: settingsStore.value("timer.short_break_minutes") || 5
                onValueModified: {
                    settingsStore.update({ "timer": { "short_break_minutes": value } })
                    pushConfig()
                }
            }
            Text { text: qsTr("short break"); color: Colors.fgDim; font.pixelSize: 12 }
            Switch {
                text: qsTr("Auto-start breaks")
                checked: settingsStore.value("timer.auto_start_breaks") === true
                onToggled: {
                    settingsStore.update({ "timer": { "auto_start_breaks": checked } })
                    pushConfig()
                }
            }
        }

        function pushConfig() {
            backend.pomodoroConfig(JSON.stringify({
                focus_minutes: settingsStore.value("timer.focus_minutes") || 25,
                short_break_minutes: settingsStore.value("timer.short_break_minutes") || 5,
                long_break_minutes: settingsStore.value("timer.long_break_minutes") || 15,
                sessions_before_long_break: settingsStore.value("timer.sessions_before_long_break") || 4,
                auto_start_breaks: settingsStore.value("timer.auto_start_breaks") === true,
                auto_start_focus: settingsStore.value("timer.auto_start_focus") === true
            }))
        }
    }
}
