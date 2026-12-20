// SPDX-License-Identifier: GPL-3.0-or-later
#include "settingsstore.h"

#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QSaveFile>
#include <QStandardPaths>

namespace {

QVariantMap defaults()
{
    QJsonObject appearance{
        {"look", "glass"}, {"smoke", 0.82}, {"tint", "#1a1c22"},
        {"shape", "notch"}, {"size", "standard"}, {"hang", 0},
        {"margin_top_px", 0}, {"shadow_enabled", true}, {"shadow_radius", 24.0},
        {"shadow_opacity", 0.45}, {"font_family", ""}, {"font_scale", 1.0},
        {"accent", "#7aa2ff"}};
    QJsonObject clock{{"format", "24h"}, {"seconds", "auto"}, {"show_date", true}, {"show_song", false}};
    QJsonObject behavior{{"open_on_hover", true}, {"hover_delay_ms", 120},
                         {"close_on_leave_ms", 300}, {"switch_tabs_on_hover", false},
                         {"auto_hide", "off"}, {"reveal_in_fullscreen", false},
                         {"reduce_animations", false}};
    QJsonObject pages;
    {
        QJsonArray order{QStringLiteral("home"), QStringLiteral("music"),
                         QStringLiteral("notifications"), QStringLiteral("timer"),
                         QStringLiteral("reminders"), QStringLiteral("clipboard"),
                         QStringLiteral("shelf"), QStringLiteral("calendar"),
                         QStringLiteral("devices"), QStringLiteral("system"),
                         QStringLiteral("apps")};
        QJsonObject enabled;
        for (const auto &p : order)
            enabled[p.toString()] = true;
        QJsonArray homeCards{QStringLiteral("notifications"), QStringLiteral("timer"),
                             QStringLiteral("reminders"), QStringLiteral("calendar")};
        pages = QJsonObject{{"order", order}, {"enabled", enabled},
                            {"home_cards", homeCards},
                            {"shortcut_calendar", "Meta+V"},
                            {"shortcut_clipboard", ""}};
    }
    QJsonObject alerts{{"notifications", true}, {"duration_ms", 4000},
                       {"over_fullscreen", false}, {"volume", true}, {"brightness", true},
                       {"charging", true}, {"network", true}, {"bluetooth", true},
                       {"caps_lock", true}, {"new_song", true}, {"sounds", false},
                       {"calendar_minutes", 5}};
    QJsonObject media{{"lyrics", true}, {"lyrics_netease", false}, {"watching", false}};
    QJsonObject timer{{"focus_minutes", 25}, {"short_break_minutes", 5},
                      {"long_break_minutes", 15}, {"sessions_before_long_break", 4},
                      {"auto_start_breaks", true}, {"auto_start_focus", false},
                      {"dnd_while_focusing", true}};
    QJsonObject clipboard;
    {
        QJsonArray excluded{QStringLiteral("keepassxc"), QStringLiteral("org.keepassxc.keepassxc"),
                            QStringLiteral("1password"), QStringLiteral("bitwarden")};
        clipboard = QJsonObject{{"enabled", true}, {"hide_while_sharing", true},
                                {"excluded_apps", excluded}};
    }
    QJsonObject systemMonitor{{"enabled", false}, {"interval_seconds", 2},
                              {"cpu", true}, {"ram", true}, {"gpu", true}, {"net", true}};
    QJsonObject root{{"schema", 1}, {"appearance", appearance}, {"clock", clock},
                     {"behavior", behavior}, {"displays_policy", "main"}, {"pages", pages},
                     {"alerts", alerts}, {"media", media}, {"timer", timer},
                     {"clipboard", clipboard}, {"system_monitor", systemMonitor},
                     {"dnd", false}, {"demo", false}};
    return root.toVariantMap();
}

void mergeInto(QVariantMap &target, const QVariantMap &patch)
{
    for (auto it = patch.begin(); it != patch.end(); ++it) {
        if (target.contains(it.key())
            && target[it.key()].typeId() == QMetaType::QVariantMap
            && it.value().typeId() == QMetaType::QVariantMap) {
            auto sub = target[it.key()].toMap();
            mergeInto(sub, it.value().toMap());
            target[it.key()] = sub;
        } else {
            target[it.key()] = it.value();
        }
    }
}

} // namespace

SettingsStore::SettingsStore(QObject *parent)
    : QObject(parent)
{
    load();
    m_debounce.setSingleShot(true);
    m_debounce.setInterval(150);
    connect(&m_debounce, &QTimer::timeout, this, [this]() {
        if (m_ownWrite) {
            m_ownWrite = false;
            return;
        }
        load();
        emit valuesChanged();
    });
    connect(&m_watcher, &QFileSystemWatcher::fileChanged, this, [this](const QString &) {
        // Editors may replace the file (watch target disappears) — re-add.
        const QString path = filePath();
        if (!m_watcher.files().contains(path) && QFile::exists(path))
            m_watcher.addPath(path);
        m_debounce.start();
    });
    const QString path = filePath();
    if (QFile::exists(path))
        m_watcher.addPath(path);
}

QString SettingsStore::filePath() const
{
    const QString dir =
        QStandardPaths::writableLocation(QStandardPaths::ConfigLocation) + QStringLiteral("/isle-kde");
    return dir + QStringLiteral("/settings.json");
}

void SettingsStore::load()
{
    QVariantMap merged = defaults();
    QFile f(filePath());
    if (f.open(QIODevice::ReadOnly)) {
        const auto doc = QJsonDocument::fromJson(f.readAll());
        if (doc.isObject())
            mergeInto(merged, doc.object().toVariantMap());
    }
    m_values = merged;
}

void SettingsStore::save() const
{
    const QString path = filePath();
    QDir().mkpath(QFileInfo(path).absolutePath());
    QSaveFile f(path);
    if (f.open(QIODevice::WriteOnly)) {
        f.write(QJsonDocument(QJsonObject::fromVariantMap(m_values)).toJson(QJsonDocument::Indented));
        f.commit();
    }
}

void SettingsStore::update(const QVariantMap &patch)
{
    mergeInto(m_values, patch);
    m_ownWrite = true;
    save();
    emit valuesChanged();
}

QVariant SettingsStore::value(const QString &dottedPath) const
{
    QVariant cur(m_values);
    for (const QString &part : dottedPath.split(QLatin1Char('.'))) {
        if (cur.typeId() != QMetaType::QVariantMap)
            return {};
        cur = cur.toMap().value(part);
    }
    return cur;
}

void SettingsStore::reset()
{
    m_values = defaults();
    m_ownWrite = true;
    save();
    emit valuesChanged();
}
