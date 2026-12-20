// SPDX-License-Identifier: GPL-3.0-or-later
// Soft drop shadow rectangle for shape containers (radius 24 / 45% default).
import QtQuick
import QtQuick.Effects
import "../theme"

Item {
    id: shadowRoot
    property Item target: parent
    property real radius: Colors.shadowRadius

    // MultiEffect shadow on the panel's silhouette (Qt 6.5+); degrades to
    // nothing when QtMultimediaEffects is unavailable (documented).
    Rectangle {
        id: silhouette
        anchors.fill: parent
        anchors.margins: radius * 0.6
        color: "black"
        radius: Metrics.radiusPanel
        visible: false
    }
    MultiEffect {
        anchors.fill: silhouette
        source: silhouette
        visible: Colors.shadowEnabled
        shadowEnabled: true
        shadowOpacity: Colors.shadowOpacity
        shadowBlur: 1.0
        shadowColor: "black"
        shadowVerticalOffset: radius * 0.18
    }
}
