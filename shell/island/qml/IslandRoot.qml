// SPDX-License-Identifier: GPL-3.0-or-later
// Isle KDE — root surface. The three presentations (Compact/Peek/Expanded) and
// the interaction FSM (docs/motion-design.md §1). Real data via `backend`.
import QtQuick
import QtQuick.Window
import "theme"
import "components"

Window {
    id: root
    visible: true
    color: "transparent"
    flags: Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.WindowDoesNotAcceptFocus

    signal openRequested(string page)
    signal closeRequested()

    // ---- interaction state machine -------------------------------------
    // compact <-> peek (hover, hover_delay_ms) ; peek <-> expanded (click) ;
    // expanded -> compact (leave, close_on_leave_ms grace)
    enum Mode { Compact, Peek, Expanded }
    property int mode: IslandRoot.Compact
    property string pendingPage: "home"
    property string activePage: "home"
    property string lastAlertPage: ""

    function toExpanded(page) {
        if (page)
            activePage = page
        mode = IslandRoot.Expanded
    }
    function toCompact() {
        mode = IslandRoot.Compact
        hoverTimer.stop()
        leaveTimer.stop()
    }

    // geometry follows the active presentation (spring-scaled by children)
    width: mode === IslandRoot.Expanded ? Metrics.expandedWidth
          : mode === IslandRoot.Peek ? Metrics.peekMaxWidth
          : Metrics.compactWidth
    height: mode === IslandRoot.Expanded
            ? (activePage === "music" && lyricsVisible ? Metrics.lyricsHeight : Metrics.expandedHeight)
            : mode === IslandRoot.Peek ? Metrics.peekMaxHeight
            : Metrics.compactHeight
    property bool lyricsVisible: false

    // The surface is full-width anchored; content is centred and sized here.
    Item {
        id: frame
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: parent.top
        width: parent.width
        height: parent.height
        clip: true

        // ---- Compact bar ------------------------------------------------
        Compact {
            id: compact
            anchors.top: parent.top
            anchors.horizontalCenter: parent.horizontalCenter
            visible: opacity > 0
            opacity: root.mode === IslandRoot.Compact ? 1 : 0
            Behavior on opacity { NumberAnimation { duration: Motion.reduced ? 0 : Motion.fadeFast } }
            onEnteredBar: hoverTimer.restart()
            onLeftBar: hoverTimer.stop()
            onClicked: root.toExpanded(root.pendingPage)
            onHoverPreview: function(page) {
                if (root.mode === IslandRoot.Compact) {
                    root.pendingPage = page
                    hoverTimer.restart()
                }
            }
        }

        // ---- Peek (hover preview) ---------------------------------------
        Item {
            id: peek
            anchors.top: parent.top
            anchors.horizontalCenter: parent.horizontalCenter
            width: Metrics.peekMaxWidth
            height: Metrics.peekMaxHeight
            visible: opacity > 0
            opacity: root.mode === IslandRoot.Peek ? 1 : 0
            Behavior on opacity { NumberAnimation { duration: Motion.reduced ? 0 : Motion.fadeFast } }

            GlassPanel {
                anchors.fill: parent
                radius: Metrics.radiusPanel
            }
            Loader {
                anchors.fill: parent
                anchors.margins: 10
                source: root.mode === IslandRoot.Peek ? peekSource(root.pendingPage) : ""
            }
            HoverHandler {
                onHoveredChanged: {
                    if (hovered) {
                        leaveTimer.stop()
                        hoverTimer.stop()
                    } else {
                        leaveTimer.restart()
                    }
                }
            }
            TapHandler {
                onTapped: root.toExpanded(root.pendingPage)
            }
        }

        // ---- Expanded ----------------------------------------------------
        Item {
            id: expanded
            anchors.top: parent.top
            anchors.horizontalCenter: parent.horizontalCenter
            width: Metrics.expandedWidth
            height: root.height
            visible: opacity > 0
            opacity: root.mode === IslandRoot.Expanded ? 1 : 0
            Behavior on opacity { NumberAnimation { duration: Motion.reduced ? 0 : Motion.fadeFast } }

            GlassPanel {
                anchors.fill: parent
                radius: Metrics.radiusPanel
            }
            Expanded {
                id: expandedView
                anchors.fill: parent
                currentPage: root.activePage
                lyricsVisible: root.lyricsVisible
                onRequestPage: function(page) { root.activePage = page }
                onRequestClose: root.toCompact()
                onLyricsToggled: function(on) { root.lyricsVisible = on }
            }
            HoverHandler {
                onHoveredChanged: {
                    if (hovered)
                        leaveTimer.stop()
                    else if (settingsStore.value("behavior.close_on_leave_ms") >= 0)
                        leaveTimer.restart()
                }
            }
        }

        // ---- Alerts (peek previews / banners) -----------------------------
        AlertLayer {
            id: alerts
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.top: parent.top
            anchors.topMargin: root.mode === IslandRoot.Compact ? Metrics.barHeight + 6 : 0
        }
    }

    function peekSource(page) {
        switch (page) {
        case "music": return "pages/Music.qml"
        case "notifications": return "pages/Notifications.qml"
        case "timer": return "pages/Timer.qml"
        case "reminders": return "pages/Reminders.qml"
        case "calendar": return "pages/Calendar.qml"
        case "clipboard": return "pages/Clipboard.qml"
        case "shelf": return "pages/Shelf.qml"
        case "home": return "pages/Home.qml"
        default: return ""
        }
    }

    Timer {
        id: hoverTimer
        interval: settingsStore.value("behavior.hover_delay_ms") || 120
        onTriggered: {
            if (settingsStore.value("behavior.open_on_hover") === false)
                return
            if (root.mode === IslandRoot.Compact)
                root.mode = IslandRoot.Peek
        }
    }
    Timer {
        id: leaveTimer
        interval: settingsStore.value("behavior.close_on_leave_ms") !== undefined
                  ? settingsStore.value("behavior.close_on_leave_ms") : 300
        onTriggered: {
            if (root.mode !== IslandRoot.Compact)
                root.toCompact()
        }
    }

    // backend alerts -> peek previews / banners
    Connections {
        target: backend
        function onAlert(kind, title, body, value) {
            alerts.show(kind, title, body, value)
        }
        function onReminderDue(id, text) {
            alerts.show("reminder", text, "", "")
            root.toExpanded("reminders")
        }
        function onPhaseFinished(finished, next) {
            alerts.show("timer", finished, next, "")
        }
    }

    // shortcuts requested from settings (best effort: Window shortcuts)
    Shortcut {
        sequence: settingsStore.value("pages.shortcut_calendar") || "Meta+V"
        onActivated: root.openRequested("calendar")
    }
    Shortcut {
        sequence: settingsStore.value("pages.shortcut_clipboard") || ""
        onActivated: root.openRequested("clipboard")
        enabled: (settingsStore.value("pages.shortcut_clipboard") || "") !== ""
    }

    onOpenRequested: function(page) { root.toExpanded(page) }

    // demo mode keeps the UI honest: everything above reads simulated events.
    Component.onCompleted: {
        if (backend.demo)
            compact.demoHint = true
        // CI self-test: visit every page once so all QML gets loaded & validated.
        if (Qt.application.arguments.indexOf("--self-test") >= 0)
            selfTestTimer.start()
    }

    Timer {
        id: selfTestTimer
        interval: 300
        repeat: true
        property int idx: 0
        property var pages: ["home", "music", "lyrics", "notifications", "timer",
                            "reminders", "clipboard", "shelf", "calendar",
                            "devices", "system", "apps"]
        property var failed: []
        onTriggered: {
            // Verify the page set on the PREVIOUS tick really loaded.
            if (idx > 0) {
                const prev = pages[idx - 1]
                // Loader.Ready === 1
                if (expandedView.pageStatus !== 1) {
                    failed.push(prev)
                    console.error("SELF-TEST FAIL: page '" + prev
                                  + "' did not load (status " + expandedView.pageStatus + ")")
                }
            }
            if (idx >= pages.length) {
                stop()
                if (failed.length > 0) {
                    console.error("SELF-TEST FAIL: broken pages: " + failed.join(", "))
                    backend.selfTestExit(1)
                } else {
                    console.log("SELF-TEST PASS: all " + pages.length + " pages loaded")
                    backend.selfTestExit(0)
                }
                return
            }
            root.mode = IslandRoot.Expanded
            root.activePage = pages[idx++]
        }
    }
}
