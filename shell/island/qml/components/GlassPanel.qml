// SPDX-License-Identifier: GPL-3.0-or-later
// Translucent glass panel; black/smoke/tint looks from settings (docs/motion-design.md §3).
import QtQuick
import "../theme"

Rectangle {
    id: panel
    property real radius: Metrics.radiusPanel
    color: Colors.glassBg
    radius: panel.radius
    border.color: Colors.stroke
    border.width: 1

    // Flat translucency is the fallback; blur-behind is requested by the
    // C++ window when KWayland is available (org_kde_kwin_blur, non-exclusive).
}
