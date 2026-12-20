// SPDX-License-Identifier: GPL-3.0-or-later
// Isle KDE — settings application (docs/configuration.md is the schema).
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Kirigami.ApplicationWindow {
    id: win
    width: 860
    height: 620
    title: qsTr("Isle KDE Settings")
    visible: true

    property var vals: settingsStore.values

    globalDrawer: Kirigami.GlobalDrawer {
        title: qsTr("Isle KDE")
        actions: [
            Kirigami.Action { text: qsTr("Appearance"); icon.name: "preferences-desktop-color"; onTriggered: stack.currentIndex = 0 },
            Kirigami.Action { text: qsTr("Clock & behavior"); icon.name: "clock"; onTriggered: stack.currentIndex = 1 },
            Kirigami.Action { text: qsTr("Modules & pages"); icon.name: "view-grid"; onTriggered: stack.currentIndex = 2 },
            Kirigami.Action { text: qsTr("Alerts"); icon.name: "preferences-desktop-notification"; onTriggered: stack.currentIndex = 3 },
            Kirigami.Action { text: qsTr("Media & timer"); icon.name: "multimedia-player"; onTriggered: stack.currentIndex = 4 },
            Kirigami.Action { text: qsTr("Diagnostics"); icon.name: "help-about"; onTriggered: stack.currentIndex = 5 }
        ]
    }

    pageStack.initialPage: pageComponent

    Component {
        id: pageComponent
        Kirigami.ScrollablePage {
            title: ["Appearance", qsTr("Clock & behavior"), qsTr("Modules & pages"),
                    qsTr("Alerts"), qsTr("Media & timer"), qsTr("Diagnostics")][stack.currentIndex]

            ColumnLayout {
                id: stack
                property int currentIndex: 0
                spacing: Kirigami.Units.largeSpacing

                // ---------------- Appearance ----------------
                Kirigami.FormLayout {
                    visible: stack.currentIndex === 0
                    ComboBox {
                        Kirigami.FormData.label: qsTr("Look")
                        model: ["glass", "smoke", "black"]
                        currentIndex: ["glass", "smoke", "black"].indexOf(vals.appearance.look)
                        onActivated: settingsStore.update({ "appearance": { "look": currentText } })
                    }
                    ComboBox {
                        Kirigami.FormData.label: qsTr("Shape")
                        model: ["notch", "pill"]
                        currentIndex: ["notch", "pill"].indexOf(vals.appearance.shape)
                        onActivated: settingsStore.update({ "appearance": { "shape": currentText } })
                    }
                    ComboBox {
                        Kirigami.FormData.label: qsTr("Size")
                        model: ["compact", "standard", "large"]
                        currentIndex: ["compact", "standard", "large"].indexOf(vals.appearance.size)
                        onActivated: settingsStore.update({ "appearance": { "size": currentText } })
                    }
                    Slider {
                        Kirigami.FormData.label: qsTr("Smoke opacity")
                        from: 0.3; to: 1.0
                        value: vals.appearance.smoke
                        onMoved: settingsStore.update({ "appearance": { "smoke": value } })
                    }
                    SpinBox {
                        Kirigami.FormData.label: qsTr("Hanging depth (px)")
                        from: 0; to: 24
                        value: vals.appearance.hang
                        onValueModified: settingsStore.update({ "appearance": { "hang": value } })
                    }
                    SpinBox {
                        Kirigami.FormData.label: qsTr("Top margin (px)")
                        from: 0; to: 64
                        value: vals.appearance.margin_top_px
                        onValueModified: settingsStore.update({ "appearance": { "margin_top_px": value } })
                    }
                    TextField {
                        Kirigami.FormData.label: qsTr("Accent colour")
                        text: vals.appearance.accent
                        onEditingFinished: settingsStore.update({ "appearance": { "accent": text } })
                    }
                    CheckBox {
                        Kirigami.FormData.label: qsTr("Shadow")
                        checked: vals.appearance.shadow_enabled
                        onToggled: settingsStore.update({ "appearance": { "shadow_enabled": checked } })
                    }
                    ComboBox {
                        Kirigami.FormData.label: qsTr("Displays")
                        model: [{ t: qsTr("Main only"), v: "main" },
                                { t: qsTr("All screens"), v: "all" },
                                { t: qsTr("Active screen"), v: "active" }]
                        textRole: "t"
                        valueRole: "v"
                        currentIndex: ["main", "all", "active"].indexOf(vals.displays_policy)
                        onActivated: settingsStore.update({ "displays_policy": currentValue })
                    }
                }

                // ---------------- Clock & behavior ----------------
                Kirigami.FormLayout {
                    visible: stack.currentIndex === 1
                    ComboBox {
                        Kirigami.FormData.label: qsTr("Clock format")
                        model: ["24h", "12h"]
                        currentIndex: ["24h", "12h"].indexOf(vals.clock.format)
                        onActivated: settingsStore.update({ "clock": { "format": currentText } })
                    }
                    ComboBox {
                        Kirigami.FormData.label: qsTr("Seconds")
                        model: [{ t: qsTr("Auto"), v: "auto" }, { t: qsTr("On"), v: true }, { t: qsTr("Off"), v: false }]
                        textRole: "t"
                        currentIndex: vals.clock.seconds === "auto" ? 0 : (vals.clock.seconds === true ? 1 : 2)
                        onActivated: settingsStore.update({ "clock": { "seconds": currentIndex === 0 ? "auto" : currentIndex === 1 } })
                    }
                    CheckBox {
                        Kirigami.FormData.label: qsTr("Show date")
                        checked: vals.clock.show_date
                        onToggled: settingsStore.update({ "clock": { "show_date": checked } })
                    }
                    CheckBox {
                        Kirigami.FormData.label: qsTr("Open on hover")
                        checked: vals.behavior.open_on_hover
                        onToggled: settingsStore.update({ "behavior": { "open_on_hover": checked } })
                    }
                    SpinBox {
                        Kirigami.FormData.label: qsTr("Hover delay (ms)")
                        from: 0; to: 2000; stepSize: 20
                        value: vals.behavior.hover_delay_ms
                        onValueModified: settingsStore.update({ "behavior": { "hover_delay_ms": value } })
                    }
                    SpinBox {
                        Kirigami.FormData.label: qsTr("Close-on-leave grace (ms)")
                        from: -1; to: 3000; stepSize: 50
                        value: vals.behavior.close_on_leave_ms
                        onValueModified: settingsStore.update({ "behavior": { "close_on_leave_ms": value } })
                    }
                    CheckBox {
                        Kirigami.FormData.label: qsTr("Reduce animations")
                        checked: vals.behavior.reduce_animations
                        onToggled: settingsStore.update({ "behavior": { "reduce_animations": checked } })
                    }
                    CheckBox {
                        Kirigami.FormData.label: qsTr("Reveal in fullscreen")
                        checked: vals.behavior.reveal_in_fullscreen
                        onToggled: settingsStore.update({ "behavior": { "reveal_in_fullscreen": checked } })
                    }
                    TextField {
                        Kirigami.FormData.label: qsTr("Calendar shortcut")
                        text: vals.pages.shortcut_calendar
                        onEditingFinished: settingsStore.update({ "pages": { "shortcut_calendar": text } })
                    }
                    TextField {
                        Kirigami.FormData.label: qsTr("Clipboard shortcut")
                        text: vals.pages.shortcut_clipboard
                        onEditingFinished: settingsStore.update({ "pages": { "shortcut_clipboard": text } })
                    }
                }

                // ---------------- Modules ----------------
                Kirigami.FormLayout {
                    visible: stack.currentIndex === 2
                    Repeater {
                        model: ["home", "music", "notifications", "timer", "reminders",
                                "clipboard", "shelf", "calendar", "devices", "system", "apps"]
                        delegate: CheckBox {
                            required property string modelData
                            Kirigami.FormData.label: modelData
                            checked: vals.pages.enabled[modelData] !== false
                            onToggled: {
                                const enabled = Object.assign({}, vals.pages.enabled)
                                enabled[modelData] = checked
                                settingsStore.update({ "pages": { "enabled": enabled } })
                            }
                        }
                    }
                }

                // ---------------- Alerts ----------------
                Kirigami.FormLayout {
                    visible: stack.currentIndex === 3
                    CheckBox {
                        Kirigami.FormData.label: qsTr("Notification banners")
                        checked: vals.alerts.notifications
                        onToggled: settingsStore.update({ "alerts": { "notifications": checked } })
                    }
                    SpinBox {
                        Kirigami.FormData.label: qsTr("Banner duration (ms)")
                        from: 500; to: 15000; stepSize: 500
                        value: vals.alerts.duration_ms
                        onValueModified: settingsStore.update({ "alerts": { "duration_ms": value } })
                    }
                    CheckBox {
                        Kirigami.FormData.label: qsTr("Banners over fullscreen")
                        checked: vals.alerts.over_fullscreen
                        onToggled: settingsStore.update({ "alerts": { "over_fullscreen": checked } })
                    }
                    CheckBox {
                        Kirigami.FormData.label: qsTr("Sounds")
                        checked: vals.alerts.sounds
                        onToggled: settingsStore.update({ "alerts": { "sounds": checked } })
                    }
                    Repeater {
                        model: [
                            { key: "volume", label: qsTr("Volume") },
                            { key: "brightness", label: qsTr("Brightness") },
                            { key: "charging", label: qsTr("Charging") },
                            { key: "network", label: qsTr("Network") },
                            { key: "bluetooth", label: qsTr("Bluetooth") },
                            { key: "caps_lock", label: qsTr("Caps Lock") },
                            { key: "new_song", label: qsTr("New song") }
                        ]
                        delegate: CheckBox {
                            required property var modelData
                            Kirigami.FormData.label: modelData.label
                            checked: vals.alerts[modelData.key]
                            onToggled: {
                                const patch = { alerts: {} }
                                patch.alerts[modelData.key] = checked
                                settingsStore.update(patch)
                            }
                        }
                    }
                    SpinBox {
                        Kirigami.FormData.label: qsTr("Calendar alerts (minutes before)")
                        from: 0; to: 120
                        value: vals.alerts.calendar_minutes
                        onValueModified: settingsStore.update({ "alerts": { "calendar_minutes": value } })
                    }
                }

                // ---------------- Media & timer ----------------
                Kirigami.FormLayout {
                    visible: stack.currentIndex === 4
                    CheckBox {
                        Kirigami.FormData.label: qsTr("Lyrics (LRCLIB)")
                        checked: vals.media.lyrics
                        onToggled: settingsStore.update({ "media": { "lyrics": checked } })
                    }
                    CheckBox {
                        Kirigami.FormData.label: qsTr("Lyrics via NetEase (China)")
                        checked: vals.media.lyrics_netease
                        onToggled: settingsStore.update({ "media": { "lyrics_netease": checked } })
                    }
                    SpinBox {
                        Kirigami.FormData.label: qsTr("Focus (minutes)")
                        from: 1; to: 120
                        value: vals.timer.focus_minutes
                        onValueModified: settingsStore.update({ "timer": { "focus_minutes": value } })
                    }
                    SpinBox {
                        Kirigami.FormData.label: qsTr("Short break (minutes)")
                        from: 1; to: 60
                        value: vals.timer.short_break_minutes
                        onValueModified: settingsStore.update({ "timer": { "short_break_minutes": value } })
                    }
                    SpinBox {
                        Kirigami.FormData.label: qsTr("Long break (minutes)")
                        from: 1; to: 120
                        value: vals.timer.long_break_minutes
                        onValueModified: settingsStore.update({ "timer": { "long_break_minutes": value } })
                    }
                    SpinBox {
                        Kirigami.FormData.label: qsTr("Sessions before long break")
                        from: 1; to: 12
                        value: vals.timer.sessions_before_long_break
                        onValueModified: settingsStore.update({ "timer": { "sessions_before_long_break": value } })
                    }
                    CheckBox {
                        Kirigami.FormData.label: qsTr("Auto-start breaks")
                        checked: vals.timer.auto_start_breaks
                        onToggled: settingsStore.update({ "timer": { "auto_start_breaks": checked } })
                    }
                    CheckBox {
                        Kirigami.FormData.label: qsTr("Auto-start focus")
                        checked: vals.timer.auto_start_focus
                        onToggled: settingsStore.update({ "timer": { "auto_start_focus": checked } })
                    }
                    CheckBox {
                        Kirigami.FormData.label: qsTr("DND while focusing")
                        checked: vals.timer.dnd_while_focusing
                        onToggled: settingsStore.update({ "timer": { "dnd_while_focusing": checked } })
                    }
                    CheckBox {
                        Kirigami.FormData.label: qsTr("Clipboard capture")
                        checked: vals.clipboard.enabled
                        onToggled: settingsStore.update({ "clipboard": { "enabled": checked } })
                    }
                    CheckBox {
                        Kirigami.FormData.label: qsTr("Hide history while sharing")
                        checked: vals.clipboard.hide_while_sharing
                        onToggled: settingsStore.update({ "clipboard": { "hide_while_sharing": checked } })
                    }
                }

                // ---------------- Diagnostics ----------------
                ColumnLayout {
                    visible: stack.currentIndex === 5
                    spacing: Kirigami.Units.smallSpacing
                    Kirigami.Heading { text: qsTr("Integration diagnostics"); level: 2 }
                    Label {
                        text: qsTr("The daemon's health report (isled --doctor) lists per-capability status:\n"
                                 + "session bus, pactl, backlight, focus script, wl-copy and more.\n"
                                 + "KWin deep-link: ")
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                    }
                    Button {
                        text: qsTr("Open Plasma notification settings")
                        icon.name: "preferences-desktop-notification"
                        onClicked: Qt.openUrlExternally("systemsettings://kcm_notifications")
                    }
                    Button {
                        text: qsTr("Reset all settings")
                        icon.name: "edit-undo"
                        onClicked: settingsStore.reset()
                    }
                    Item { Layout.preferredHeight: Kirigami.Units.largeSpacing }
                    Kirigami.Heading { text: qsTr("Demo mode"); level: 2 }
                    Label {
                        text: qsTr("Run `isle-island --demo` for a non-invasive preview with simulated events. "
                                 + "It changes no system state and takes over no services.")
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                    }
                }
            }
        }
    }
}
