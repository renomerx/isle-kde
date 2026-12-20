// SPDX-License-Identifier: GPL-3.0-or-later
// Isle KDE — shared settings store (~/.config/isle-kde/settings.json).
// Atomic writes, file-watch reload, schema-1 defaults (docs/configuration.md).
#pragma once

#include <QFileSystemWatcher>
#include <QObject>
#include <QVariantMap>
#include <QTimer>

class SettingsStore : public QObject
{
    Q_OBJECT
    Q_PROPERTY(QVariantMap values READ values NOTIFY valuesChanged)
public:
    explicit SettingsStore(QObject *parent = nullptr);

    QVariantMap values() const { return m_values; }

    /// Deep-merge `patch` into the document and save atomically.
    Q_INVOKABLE void update(const QVariantMap &patch);
    Q_INVOKABLE QVariant value(const QString &dottedPath) const;
    Q_INVOKABLE void reset();

signals:
    void valuesChanged();

private:
    void load();
    void save() const;
    QString filePath() const;

    QVariantMap m_values;
    QFileSystemWatcher m_watcher;
    QTimer m_debounce;
    bool m_ownWrite = false;
};
