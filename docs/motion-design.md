# Motion & Visual System — Isle KDE

This is the implementation contract for the visual experience. It adopts
upstream Isle's product-spec motion values exactly (they are well-engineered)
and adds the KDE-specific rendering decisions. Single source of truth in code:
`shell/island/qml/theme/Motion.qml`, `Metrics.qml`, `Colors.qml`.

## 1. Springs (the heart)

| Use | spring (k) | damping (c) | mass | ζ | behaviour |
|---|---|---|---|---|---|
| Size (w/h), presentation morph | **155** | **18** | 1 | 0.72 | ≈3.5–3.8 % overshoot, peak ≈ 0.37 s, settled ≈ 0.57 s (≈ `cubic-bezier(.34,1.32,.5,1)` over 0.62 s) |
| Corner radius, shoulders | 155 | **24.9** | 1 | 1.00 | same speed, no overshoot |
| Hero micro-motion (cover settle) | 155 | 22 | 1 | 0.88 | gentle |

Implementation: `SpringAnimation` from QtQuick with `spring: 155; damping: 18;
epsilon: 0.05` (mass fixed at 1 in Qt's model — the same damped harmonic
oscillator). Radii/shoulders additionally **clamp per frame** so a corner never
exceeds half the visible body's smaller dimension (outline stays clean at every
intermediate size). With `reduceAnimations: true`, all behaviours are disabled
and values snap to end state.

## 2. Transitions

| Transition | Spec |
|---|---|
| Content cross-fade | outgoing 160 ms (OpacityAnimator), incoming 320 ms starting after 120 ms delay; **no scaling** |
| Page change | slide 48 px (direction of travel) + fade, 260 ms ease-out |
| New song while compact shows one | old cover/title fade 160 ms → width spring → fade in 320 ms after 200 ms |
| Lyrics arrival | fade in 320 ms |
| Alert ring sweeps | 0 → value over 1 s, starting 350 ms in |
| Peek → Expanded | one spring (155/18) on width/height; header/content cross-fade per above |
| Alert push-in | slide from above + fade, spring 155/22 |

## 3. Surfaces

- **Glass**: `Glass.qml` — fill `Qt.rgba(tint, opacity)`; smoked preset
  (opacity 0.82, tint black), clear glass (0.55), dark glass (0.92). Blur-behind
  requests `org_kde_kwin_blur` through `BlurBehind.cpp` at window creation when
  the KWin effect is present (capability probe); otherwise the surface stays
  translucent without blur (documented degradation).
- **Shadows**: layered `RectangularShadow`-style gradient rectangles
  (`Shadow.qml`); radius/offset/opacity configurable (settings `shadow.*`).
- **Shape**: notch (joined to top with shoulders) or pill (floating, fully
  rounded). Radii from `Metrics.qml`, animated per §1.
- **Typography**: system font stack (Noto Sans on Debian); settings
  `font.family`, `font.scale`; large-island type +12 % per upstream.

## 4. Performance budget (binding)

1. Idle: ≤ 1 wake-up/minute (clock tick; seconds tick only when enabled).
   No polling of anything, ever; all system state arrives via D-Bus signals,
   `pactl subscribe`, udev netlink or inotify.
2. Animate only while a spring moves: `AnimationController`-free design — every
   `Behavior`/`Animator` is inside a binding that only changes on events.
3. Tick only the visible page: scrubber 4 Hz (music/lyrics only), timer 1 Hz
   (timer/home while running), closed-island ring 0.2 Hz. Nothing else has a
   timer.
4. MPRIS position reads only while music/lyrics visible (`SetWatching(true)`),
   with upstream's 0.35/0.5/10 s catch-up cadence; `SetWatching(false)` on hide.
5. Blur/shadows: cached; no per-frame ShaderEffect unless the user drags a
   slider (preview mode of settings only).
6. Targets (release gate): idle CPU ≈ 0 % (one tick/min); expanding island ≤
   2 ms frame budget of app CPU on Skylake-era hardware; RSS: isled ≤ 45 MB,
   isle-island ≤ 90 MB typical.

## 5. Interaction timings (from upstream spec, adopted)

| Input | Behaviour | Timing |
|---|---|---|
| Pointer rest on notch | open default page | 120 ms (settings 60–1000, or click-only) |
| Pointer leaves open island | close | 300 ms (not while typing/dragging) |
| Pointer on alert | hold | dismiss 1.5 s after leave |
| Hover tab (if enabled) | switch page | 150 ms rest |
| Header scroll/swipe | change page | ≤ 1 step / 0.2 s |
| Esc | clear search → close | immediate |

## 6. Palette (Glass default)

Tokens in `Colors.qml`; all user-overridable. Designed against WhiteSur Dark
and Breeze Dark wallpapers: surface `#0d0d10` @ 0.92, glass tint `#1a1c22`,
accent `#7aa2ff` (indigo DND chip), text `#f2f3f7`, secondary `#a7adbd`,
success `#4ade80`, warning `#fbbf24`, danger `#f87171`. Light preset mirrors
upstream's light island. Contrast checked ≥ 4.5:1 for body text (accessibility
option: high-contrast border).
