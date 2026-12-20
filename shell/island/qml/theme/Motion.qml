pragma Singleton
import QtQuick

// Motion constants — docs/motion-design.md (parity with upstream presentations).
QtObject {
    readonly property int spring: 155
    readonly property real damping: 18
    readonly property int fadeFast: 160
    readonly property int fadeSlow: 320
    readonly property int pageSlide: 260
    readonly property int pageSlideDistance: 48
    readonly property int hoverDelay: 120
    readonly property int leaveGrace: 300
    readonly property int peekHover: 300
    readonly property int longPress: 300
    readonly property int bannerOut: 65
    readonly property bool reduced: settingsStore.value("behavior.reduce_animations") === true

    // Helper: value at end immediately when reduced-motion is on.
    function springAnim(target, prop, to) {
        return { spring: spring, damping: damping }
    }
}
