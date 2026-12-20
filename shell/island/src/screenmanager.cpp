// SPDX-License-Identifier: GPL-3.0-or-later
#include "screenmanager.h"

#include "backendbridge.h"
#include "settingsstore.h"

#include <QCursor>
#include <QGuiApplication>
#include <QSet>

ScreenManager::ScreenManager(BackendBridge *backend, SettingsStore *settings, bool demo,
                             QObject *parent)
    : QObject(parent)
    , m_backend(backend)
    , m_settings(settings)
    , m_demo(demo)
{
    connect(static_cast<QGuiApplication *>(QGuiApplication::instance()),
            &QGuiApplication::screenAdded, this, [this](QScreen *) { rebuild(); });
    connect(static_cast<QGuiApplication *>(QGuiApplication::instance()),
            &QGuiApplication::screenRemoved, this, [this](QScreen *) { rebuild(); });
    connect(m_settings, &SettingsStore::valuesChanged, this, &ScreenManager::rebuild);
    rebuild();
}

QString ScreenManager::policy() const
{
    return m_settings->value(QStringLiteral("displays_policy")).toString();
}

void ScreenManager::rebuild()
{
    const QList<QScreen *> screens = QGuiApplication::screens();
    QScreen *primary = QGuiApplication::primaryScreen();
    const QString pol = policy();

    QSet<QScreen *> want;
    if (pol == QStringLiteral("all")) {
        for (QScreen *s : screens)
            want.insert(s);
    } else if (pol == QStringLiteral("active")) {
        // Best-effort active screen: the one with the cursor, else primary.
        QScreen *active = QGuiApplication::screenAt(QCursor::pos());
        want.insert(active ? active : primary);
    } else {
        want.insert(primary);
    }

    // Drop windows for screens that left or fell out of policy.
    const auto existing = m_windows.keys();
    for (QScreen *s : existing) {
        if (!want.contains(s)) {
            m_windows.take(s)->deleteLater();
        }
    }

    for (QScreen *s : want) {
        if (m_windows.contains(s))
            continue;
        auto *w = new IslandWindow(s, m_backend, m_settings, m_demo, this);
        m_windows.insert(s, w);
        connect(w, &IslandWindow::openRequested, this, &ScreenManager::openRequested);
    }
}
