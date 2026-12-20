// SPDX-License-Identifier: GPL-3.0-or-later
// isle-settings — the Isle KDE settings application (live preview).
#include "settingsstore.h"

#include <QCommandLineParser>
#include <QFile>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QStandardPaths>

#ifdef HAVE_KF6
#include <KAboutData>
#include <KLocalizedString>
#endif

int main(int argc, char *argv[])
{
    QGuiApplication app(argc, argv);
    QGuiApplication::setApplicationName(QStringLiteral("isle-settings"));
    QGuiApplication::setApplicationVersion(QStringLiteral(ISLE_VERSION));
    QGuiApplication::setOrganizationName(QStringLiteral("RENOMERX"));
    if (qEnvironmentVariableIsEmpty("QT_QUICK_CONTROLS_STYLE"))
        qputenv("QT_QUICK_CONTROLS_STYLE", "org.kde.desktop");

#ifdef HAVE_KF6
    KLocalizedString::setApplicationDomain("isle-kde");
    KAboutData about(QStringLiteral("isle-settings"), i18n("Isle KDE Settings"),
                     QStringLiteral(ISLE_VERSION),
                     i18n("Appearance, modules, alerts and diagnostics"),
                     KAboutLicense::GPL_V3, i18n("© 2026 RENOMERX / Isle KDE contributors"));
    KAboutData::setApplicationData(about);
#endif

    QCommandLineParser parser;
    parser.addHelpOption();
    parser.addVersionOption();
    parser.process(app);

    SettingsStore settings;

    QQmlApplicationEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("settingsStore"), &settings);
    QString qml = QStringLiteral(ISLE_QML_DIR) + QStringLiteral("/Main.qml");
    if (!QFile::exists(qml)) {
        qml = QStandardPaths::locate(QStandardPaths::GenericDataLocation,
                                     QStringLiteral("isle-kde/settings-qml/Main.qml"));
    }
    engine.load(QUrl::fromLocalFile(qml));
    if (engine.rootObjects().isEmpty())
        return 1;
    return app.exec();
}
