// SPDX-License-Identifier: GPL-3.0-or-later
// Isle KDE — one island surface per screen (wlr-layer-shell via LayerShellQt).
#pragma once

#include <QQmlApplicationEngine>
#include <QQuickWindow>
#include <QScreen>

class BackendBridge;
class SettingsStore;

class IslandWindow : public QObject
{
    Q_OBJECT
public:
    IslandWindow(QScreen *screen, BackendBridge *backend, SettingsStore *settings,
                 bool demo, QObject *parent = nullptr);

    QQuickWindow *window() const { return m_window; }
    QScreen *screen() const { return m_screen; }

    /// Re-apply layer-shell properties after settings/geometry changes.
    Q_INVOKABLE void applyShellProperties();

signals:
    void openRequested(const QString &page);
    void closeRequested();

private:
    void attachBlurBehind();

    QScreen *m_screen;
    QQuickWindow *m_window = nullptr;
    QQmlApplicationEngine *m_engine = nullptr;
    BackendBridge *m_backend;
    SettingsStore *m_settings;
    bool m_demo;
};
