// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Shapes
import "../theme"

// Circular progress ring (timer page) — Canvas-free, GPU shape.
Item {
    id: ring
    property real progress: 0.0          // 0..1
    property real thickness: 7
    property color fg: Colors.accent
    property color track: Qt.rgba(1, 1, 1, 0.10)

    Shape {
        anchors.fill: parent
        ShapePath {
            strokeWidth: ring.thickness
            strokeColor: ring.track
            fillColor: "transparent"
            capShape: ShapePath.RoundCap
            PathAngleArc {
                centerX: ring.width / 2; centerY: ring.height / 2
                radiusX: Math.min(ring.width, ring.height) / 2 - ring.thickness
                radiusY: radiusX
                startAngle: -90; sweepAngle: 360
            }
        }
        ShapePath {
            strokeWidth: ring.thickness
            strokeColor: ring.fg
            fillColor: "transparent"
            capShape: ShapePath.RoundCap
            PathAngleArc {
                centerX: ring.width / 2; centerY: ring.height / 2
                radiusX: Math.min(ring.width, ring.height) / 2 - ring.thickness
                radiusY: radiusX
                startAngle: -90; sweepAngle: Math.max(0.001, Math.min(360, ring.progress * 360))
            }
        }
    }
}
