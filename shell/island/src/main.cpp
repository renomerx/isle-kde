// SPDX-License-Identifier: GPL-3.0-or-later
// isle-island — the Isle KDE notch. Wayland/KWin only (wlr-layer-shell).
#include "backendbridge.h"
#include "screenmanager.h"
#include "settingsstore.h"

#include <QCommandLineParser>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQuickWindow>
#include <QTimer>

#ifdef HAVE_KF6
#include <KAboutData>
#include <KLocalizedString>
#endif

int main(int argc, char *argv[])
{
    // layer-shell-qt is a Qt Wayland shell-integration plugin; it must be
    // selected BEFORE the QPA creates any surface, otherwise the window ends
    // up as an ordinary xdg-shell window floating mid-screen.
    const bool waylandSession =
        qEnvironmentVariable("XDG_SESSION_TYPE") == QLatin1String("wayland");
    if (waylandSession)
        qputenv("QT_WAYLAND_SHELL_INTEGRATION", "layershell");

    QGuiApplication app(argc, argv);
    QGuiApplication::setApplicationName(QStringLiteral("isle-island"));
    QGuiApplication::setApplicationVersion(QStringLiteral(ISLE_VERSION));
    QGuiApplication::setOrganizationName(QStringLiteral("RENOMERX"));
    // KDE desktop style for any controls the pages use.
    QQuickWindow::setDefaultAlphaBuffer(true);
    if (qEnvironmentVariableIsEmpty("QT_QUICK_CONTROLS_STYLE"))
        qputenv("QT_QUICK_CONTROLS_STYLE", "org.kde.desktop");

#ifdef HAVE_KF6
    KLocalizedString::setApplicationDomain("isle-kde");
    KAboutData about(QStringLiteral("isle-island"), i18n("Isle KDE"),
                     QStringLiteral(ISLE_VERSION), i18n("A notch-style island for KDE Plasma"),
                     KAboutLicense::GPL_V3, i18n("© 2026 RENOMERX / Isle KDE contributors"));
    about.setOtherText(i18n("Based on Isle by zickrian"));
    KAboutData::setApplicationData(about);
#endif

    QCommandLineParser parser;
    parser.setApplicationDescription(QStringLiteral(
        "Isle KDE island (layer-shell notch). Requires KWin Wayland."));
    parser.addHelpOption();
    parser.addVersionOption();
    QCommandLineOption demoOpt({QStringLiteral("demo")},
                               QStringLiteral("Demo mode: simulated events, no system integration"));
    QCommandLineOption selfTestOpt({QStringLiteral("self-test")},
                                   QStringLiteral("Run demo mode for 3 s and exit 0 (CI smoke)"));
    parser.addOption(demoOpt);
    parser.addOption(selfTestOpt);
    parser.process(app);

    const bool demo = parser.isSet(demoOpt) || parser.isSet(selfTestOpt);

    // Real runs require KWin Wayland (wlr-layer-shell). Demo/self-test is a
    // non-invasive preview and runs on any platform (CI smoke uses Xvfb/xcb).
    if (!demo && !waylandSession) {
        qWarning("isle-island: Wayland session required (XDG_SESSION_TYPE=%s). "
                 "On X11 layer-shell surfaces are unavailable (documented limitation).",
                 qgetenv("XDG_SESSION_TYPE").constData());
        return 2;
    }

    SettingsStore settings;
    BackendBridge backend(demo);
    ScreenManager screens(&backend, &settings, demo);

    if (parser.isSet(selfTestOpt)) {
        // CI smoke: demo drives the UI for 3 seconds, then exit cleanly.
        QTimer::singleShot(3000, &app, &QCoreApplication::quit);
    }

    return app.exec();
}
