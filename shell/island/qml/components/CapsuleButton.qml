// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Controls
import "../theme"

// Capsule button — icon + optional label (docs/motion-design.md §4).
Button {
    id: control
    property string iconName: ""
    property color bg: Qt.rgba(1, 1, 1, 0.08)
    property color bgHover: Qt.rgba(1, 1, 1, 0.16)
    property color fgColor: Colors.fg
    property int fontSize: 13

    implicitHeight: 34
    leftPadding: iconName !== "" && text === "" ? 0 : 14
    rightPadding: leftPadding

    background: Rectangle {
        radius: height / 2
        color: control.down ? control.bgHover : (control.hovered ? control.bgHover : control.bg)
        border.color: Colors.stroke
        Behavior on color { NumberAnimation { duration: Motion.reduced ? 0 : Motion.fadeFast } }
    }
    contentItem: Row {
        spacing: 7
        anchors.centerIn: parent
        Image {
            visible: control.iconName !== ""
            source: control.iconName !== "" ? "image://icon/" + control.iconName : ""
            sourceSize.width: Metrics.pageIcon
            sourceSize.height: Metrics.pageIcon
            anchors.verticalCenter: parent.verticalCenter
        }
        Text {
            visible: control.text !== ""
            text: control.text
            color: control.fgColor
            font.pixelSize: control.fontSize
            anchors.verticalCenter: parent.verticalCenter
        }
    }
}
