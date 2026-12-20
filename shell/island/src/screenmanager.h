// SPDX-License-Identifier: GPL-3.0-or-later
// Isle KDE — one IslandWindow per screen, honouring settings.displays_policy.
#pragma once

#include "islandwindow.h"

#include <QObject>
#include <QScreen>
#include <QHash>

class BackendBridge;
class SettingsStore;

class ScreenManager : public QObject
{
    Q_OBJECT
public:
    ScreenManager(BackendBridge *backend, SettingsStore *settings, bool demo,
                  QObject *parent = nullptr);

signals:
    void openRequested(const QString &page);

private:
    void rebuild();
    QString policy() const;

    BackendBridge *m_backend;
    SettingsStore *m_settings;
    bool m_demo;
    QHash<QScreen *, IslandWindow *> m_windows;
};
