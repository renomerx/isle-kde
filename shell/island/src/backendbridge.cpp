// SPDX-License-Identifier: GPL-3.0-or-later
#include "backendbridge.h"

#include <QClipboard>
#include <QDBusConnectionInterface>
#include <QDBusMessage>
#include <QDBusPendingCallWatcher>
#include <QDBusReply>
#include <QDateTime>
#include <QGuiApplication>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QtDBus/qdbusextratypes.h> // QDBusVariant

namespace {
const QString kService = QStringLiteral("io.github.renomerx.isle.Daemon");
const QString kPath = QStringLiteral("/io/github/renomerx/isle/Daemon");
const QString kRoot = QStringLiteral("io.github.renomerx.isle.");
}

BackendBridge::BackendBridge(bool demo, QObject *parent)
    : QObject(parent)
    , m_demo(demo)
{
    m_nowPlaying = QStringLiteral("{\"available\":false,\"status\":\"Stopped\",\"rate\":1}");
    m_lyrics = QStringLiteral("{\"status\":\"none\",\"lines\":[]}");
    m_players = QStringLiteral("[]");
    m_pomodoro = QStringLiteral("{\"phase\":\"idle\",\"running\":false,\"remaining_ms\":0,\"duration_ms\":1500000,\"completed_sessions\":0,\"today_sessions\":0,\"today_focus_ms\":0}");
    m_todo = QStringLiteral("[]");
    m_calendar = QStringLiteral("[]");
    m_shelf = QStringLiteral("[]");
    m_clipboard = QStringLiteral("[]");
    m_reminders = QStringLiteral("[]");
    m_system = QStringLiteral("{\"battery\":null,\"network\":{\"connected\":false},\"bluetooth\":[],\"camera_in_use\":false,\"fullscreen\":false}");
    m_notifications = QStringLiteral("[]");
    m_volume = QStringLiteral("{\"available\":false,\"percent\":0,\"muted\":false,\"sink_name\":\"\"}");
    m_brightness = QStringLiteral("{\"available\":false,\"percent\":0,\"device\":\"\"}");

    if (m_demo) {
        connect(&m_demoTimer, &QTimer::timeout, this, &BackendBridge::demoTick);
        m_demoTimer.start(2000);
        demoTick();
    } else {
        ensureConnected();
    }
}

void BackendBridge::ensureConnected()
{
    if (m_connected || m_demo)
        return;
    QDBusConnection bus = QDBusConnection::sessionBus();
    if (!bus.isConnected())
        return;

    // Live updates: PropertiesChanged on the daemon's object path.
    bus.connect(kService, kPath, QStringLiteral("org.freedesktop.DBus.Properties"),
                QStringLiteral("PropertiesChanged"), this,
                SLOT(onPropertiesChanged(QString, QVariantMap, QStringList)));

    // Interface-specific signals.
    bus.connect(kService, kPath, kRoot + QStringLiteral("Notify1"),
                QStringLiteral("Incoming"), this, SLOT(onIncoming(QString)));
    bus.connect(kService, kPath, kRoot + QStringLiteral("Notify1"),
                QStringLiteral("Closed"), this, SLOT(onClosed(qulonglong, QString)));
    bus.connect(kService, kPath, kRoot + QStringLiteral("Reminders1"),
                QStringLiteral("Due"), this, SLOT(onReminderDue(qulonglong, QString)));
    bus.connect(kService, kPath, kRoot + QStringLiteral("Pomodoro1"),
                QStringLiteral("PhaseFinished"), this, SLOT(onPhaseFinished(QString, QString)));
    bus.connect(kService, kPath, kRoot + QStringLiteral("Volume1"),
                QStringLiteral("Changed"), this, SLOT(onVolumeChanged(QString)));
    bus.connect(kService, kPath, kRoot + QStringLiteral("Brightness1"),
                QStringLiteral("Changed"), this, SLOT(onBrightnessChanged(QString)));

    // Daemon lifecycle.
    bus.connect(QStringLiteral("org.freedesktop.DBus"), QStringLiteral("/org/freedesktop/DBus"),
                QStringLiteral("org.freedesktop.DBus"), QStringLiteral("NameOwnerChanged"),
                this, SLOT(onNameOwnerChanged(QString, QString, QString)));

    m_connected = true;

    const bool running = bus.interface() && bus.interface()->isServiceRegistered(kService);
    if (running != m_daemonRunning) {
        m_daemonRunning = running;
        emit daemonRunningChanged();
    }
    if (running)
        refreshAll();
}

// ---------- property plumbing ------------------------------------------

void BackendBridge::setIfChanged(QString &target, const QString &value,
                                 void (BackendBridge::*signal)())
{
    if (target != value) {
        target = value;
        emit(this->*signal)();
    }
}

void BackendBridge::onPropertiesChanged(const QString &iface, const QVariantMap &changed,
                                        const QStringList &)
{
    for (auto it = changed.begin(); it != changed.end(); ++it) {
        const QString json = it.value().toString();
        const QString name = iface + QLatin1Char('.') + it.key();
        if (name == kRoot + QStringLiteral("Notify1.DndState")) {
            // zbus sends the JSON bool as text ("true"/"false") here.
            const bool on = json == QLatin1String("true") || it.value().toBool();
            if (on != m_notificationsDnd) {
                m_notificationsDnd = on;
                emit notificationsDndChanged();
            }
        } else if (name == kRoot + QStringLiteral("Media1.NowPlaying"))
            setIfChanged(m_nowPlaying, json, &BackendBridge::nowPlayingChanged);
        else if (name == kRoot + QStringLiteral("Media1.Lyrics"))
            setIfChanged(m_lyrics, json, &BackendBridge::lyricsChanged);
        else if (name == kRoot + QStringLiteral("Media1.Players"))
            setIfChanged(m_players, json, &BackendBridge::playersChanged);
        else if (name == kRoot + QStringLiteral("Pomodoro1.State"))
            setIfChanged(m_pomodoro, json, &BackendBridge::pomodoroChanged);
        else if (name == kRoot + QStringLiteral("Todo1.Items"))
            setIfChanged(m_todo, json, &BackendBridge::todoChanged);
        else if (name == kRoot + QStringLiteral("Calendar1.Events"))
            setIfChanged(m_calendar, json, &BackendBridge::calendarChanged);
        else if (name == kRoot + QStringLiteral("Shelf1.Items"))
            setIfChanged(m_shelf, json, &BackendBridge::shelfChanged);
        else if (name == kRoot + QStringLiteral("Clipboard1.Items"))
            setIfChanged(m_clipboard, json, &BackendBridge::clipboardChanged);
        else if (name == kRoot + QStringLiteral("Reminders1.Items"))
            setIfChanged(m_reminders, json, &BackendBridge::remindersChanged);
        else if (name == kRoot + QStringLiteral("System1.State"))
            setIfChanged(m_system, json, &BackendBridge::systemChanged);
        else if (name == kRoot + QStringLiteral("Notify1.Items"))
            setIfChanged(m_notifications, json, &BackendBridge::notificationsChanged);
        else if (name == kRoot + QStringLiteral("Volume1.State"))
            setIfChanged(m_volume, json, &BackendBridge::volumeChanged);
        else if (name == kRoot + QStringLiteral("Brightness1.State"))
            setIfChanged(m_brightness, json, &BackendBridge::brightnessChanged);
    }
}

void BackendBridge::setDndJson(const QString &json)
{
    const bool on = json == QLatin1String("true") || json == QLatin1String("on");
    if (on != m_notificationsDnd) {
        m_notificationsDnd = on;
        emit notificationsDndChanged();
    }
}

void BackendBridge::onIncoming(const QString &json)
{
    // Live banner: also mirrored into history by isled (Items update follows).
    const auto doc = QJsonDocument::fromJson(json.toUtf8());
    const auto obj = doc.object();
    emit alert(QStringLiteral("notification"),
               obj.value(QStringLiteral("summary")).toString(),
               obj.value(QStringLiteral("body")).toString(),
               obj.value(QStringLiteral("app")).toString());
}

void BackendBridge::onClosed(qulonglong, const QString &) {}

void BackendBridge::onReminderDue(qulonglong id, const QString &text)
{
    emit reminderDue(id, text);
    emit alert(QStringLiteral("reminder"), text, QString(), QString());
}

void BackendBridge::onPhaseFinished(const QString &finished, const QString &next)
{
    emit phaseFinished(finished, next);
    emit alert(QStringLiteral("timer"),
               finished == QStringLiteral("focus") ? QStringLiteral("Focus finished")
                                                   : QStringLiteral("Break finished"),
               next, QString());
}

void BackendBridge::onVolumeChanged(const QString &json)
{
    setIfChanged(m_volume, json, &BackendBridge::volumeChanged);
    const auto obj = QJsonDocument::fromJson(json.toUtf8()).object();
    emit alert(QStringLiteral("volume"), QStringLiteral("Volume"),
               QString(), QString::number(obj.value(QStringLiteral("percent")).toInt()));
}

void BackendBridge::onBrightnessChanged(const QString &json)
{
    setIfChanged(m_brightness, json, &BackendBridge::brightnessChanged);
    const auto obj = QJsonDocument::fromJson(json.toUtf8()).object();
    emit alert(QStringLiteral("brightness"), QStringLiteral("Brightness"),
               QString(), QString::number(obj.value(QStringLiteral("percent")).toInt()));
}

void BackendBridge::onNameOwnerChanged(const QString &name, const QString &oldOwner,
                                       const QString &newOwner)
{
    if (name != kService)
        return;
    const bool running = !newOwner.isEmpty();
    if (running != m_daemonRunning) {
        m_daemonRunning = running;
        emit daemonRunningChanged();
    }
    if (running && oldOwner.isEmpty())
        refreshAll();
}

void BackendBridge::call(const QString &iface, const QString &method, const QVariantList &args)
{
    if (m_demo || !QDBusConnection::sessionBus().isConnected())
        return;
    QDBusMessage msg = QDBusMessage::createMethodCall(kService, kPath, kRoot + iface, method);
    for (const auto &a : args)
        msg << a;
    QDBusConnection::sessionBus().asyncCall(msg);
}

void BackendBridge::getProp(const QString &iface, const QString &name,
                            void (BackendBridge::*setter)(const QString &))
{
    QDBusMessage msg = QDBusMessage::createMethodCall(
        kService, kPath, QStringLiteral("org.freedesktop.DBus.Properties"), QStringLiteral("Get"));
    msg << kRoot + iface << name;
    QDBusPendingCallWatcher *watcher = new QDBusPendingCallWatcher(
        QDBusConnection::sessionBus().asyncCall(msg), this);
    connect(watcher, &QDBusPendingCallWatcher::finished, this,
            [this, setter](QDBusPendingCallWatcher *w) {
                w->deleteLater();
                const QDBusReply<QDBusVariant> reply = w->reply();
                if (reply.isValid())
                    (this->*setter)(reply.value().variant().toString());
            });
}

void BackendBridge::refreshAll()
{
    if (m_demo)
        return;
    getProp(QStringLiteral("Media1"), QStringLiteral("NowPlaying"), &BackendBridge::setNowPlayingJson);
    getProp(QStringLiteral("Media1"), QStringLiteral("Lyrics"), &BackendBridge::setLyricsJson);
    getProp(QStringLiteral("Media1"), QStringLiteral("Players"), &BackendBridge::setPlayersJson);
    getProp(QStringLiteral("Pomodoro1"), QStringLiteral("State"), &BackendBridge::setPomodoroJson);
    getProp(QStringLiteral("Todo1"), QStringLiteral("Items"), &BackendBridge::setTodoJson);
    getProp(QStringLiteral("Calendar1"), QStringLiteral("Events"), &BackendBridge::setCalendarJson);
    getProp(QStringLiteral("Shelf1"), QStringLiteral("Items"), &BackendBridge::setShelfJson);
    getProp(QStringLiteral("Clipboard1"), QStringLiteral("Items"), &BackendBridge::setClipboardJson);
    getProp(QStringLiteral("Reminders1"), QStringLiteral("Items"), &BackendBridge::setRemindersJson);
    getProp(QStringLiteral("System1"), QStringLiteral("State"), &BackendBridge::setSystemJson);
    getProp(QStringLiteral("Notify1"), QStringLiteral("Items"), &BackendBridge::setNotificationsJson);
    getProp(QStringLiteral("Notify1"), QStringLiteral("DndState"), &BackendBridge::setDndJson);
    getProp(QStringLiteral("Volume1"), QStringLiteral("State"), &BackendBridge::setVolumeJson);
    getProp(QStringLiteral("Brightness1"), QStringLiteral("State"), &BackendBridge::setBrightnessJson);
}

// Internal setters used by getProp lambdas.
#define ISLE_JSON_SETTER(name, member, sig)                                                  \
    void BackendBridge::name(const QString &json) { setIfChanged(member, json, &BackendBridge::sig); }

ISLE_JSON_SETTER(setNowPlayingJson, m_nowPlaying, nowPlayingChanged)
ISLE_JSON_SETTER(setLyricsJson, m_lyrics, lyricsChanged)
ISLE_JSON_SETTER(setPlayersJson, m_players, playersChanged)
ISLE_JSON_SETTER(setPomodoroJson, m_pomodoro, pomodoroChanged)
ISLE_JSON_SETTER(setTodoJson, m_todo, todoChanged)
ISLE_JSON_SETTER(setCalendarJson, m_calendar, calendarChanged)
ISLE_JSON_SETTER(setShelfJson, m_shelf, shelfChanged)
ISLE_JSON_SETTER(setClipboardJson, m_clipboard, clipboardChanged)
ISLE_JSON_SETTER(setRemindersJson, m_reminders, remindersChanged)
ISLE_JSON_SETTER(setSystemJson, m_system, systemChanged)
ISLE_JSON_SETTER(setNotificationsJson, m_notifications, notificationsChanged)
ISLE_JSON_SETTER(setVolumeJson, m_volume, volumeChanged)
ISLE_JSON_SETTER(setBrightnessJson, m_brightness, brightnessChanged)

// ---------- actions ----------------------------------------------------

void BackendBridge::playPause() { call(QStringLiteral("Media1"), QStringLiteral("PlayPause")); }
void BackendBridge::next() { call(QStringLiteral("Media1"), QStringLiteral("Next")); }
void BackendBridge::previous() { call(QStringLiteral("Media1"), QStringLiteral("Previous")); }
void BackendBridge::seek(qint64 positionUs)
{
    call(QStringLiteral("Media1"), QStringLiteral("SetPosition"), {QVariant(positionUs)});
}
void BackendBridge::setWatching(bool watching)
{
    call(QStringLiteral("Media1"), QStringLiteral("SetWatching"), {QVariant(watching)});
}
void BackendBridge::setLyricsEnabled(bool enabled)
{
    call(QStringLiteral("Media1"), QStringLiteral("SetLyrics"), {QVariant(enabled)});
}
void BackendBridge::choosePlayer(const QString &name)
{
    call(QStringLiteral("Media1"), QStringLiteral("Choose"), {name});
}
void BackendBridge::dismissPlayer()
{
    call(QStringLiteral("Media1"), QStringLiteral("Dismiss"));
}
void BackendBridge::raisePlayer()
{
    call(QStringLiteral("Media1"), QStringLiteral("Raise"));
}

void BackendBridge::pomodoroStart() { call(QStringLiteral("Pomodoro1"), QStringLiteral("Start")); }
void BackendBridge::pomodoroPause() { call(QStringLiteral("Pomodoro1"), QStringLiteral("Pause")); }
void BackendBridge::pomodoroStop() { call(QStringLiteral("Pomodoro1"), QStringLiteral("Stop")); }
void BackendBridge::pomodoroSkip() { call(QStringLiteral("Pomodoro1"), QStringLiteral("Skip")); }
void BackendBridge::pomodoroConfig(const QString &json)
{
    call(QStringLiteral("Pomodoro1"), QStringLiteral("SetConfig"), {json});
}

void BackendBridge::todoAdd(const QString &text)
{
    call(QStringLiteral("Todo1"), QStringLiteral("Add"), {text});
}
void BackendBridge::todoSetDone(quint64 id, bool done)
{
    call(QStringLiteral("Todo1"), QStringLiteral("SetDone"), {QVariant(id), QVariant(done)});
}
void BackendBridge::todoRemove(quint64 id)
{
    call(QStringLiteral("Todo1"), QStringLiteral("Remove"), {QVariant(id)});
}
void BackendBridge::todoClearDone()
{
    call(QStringLiteral("Todo1"), QStringLiteral("ClearDone"));
}

void BackendBridge::calendarAdd(const QString &date, const QString &text)
{
    call(QStringLiteral("Calendar1"), QStringLiteral("Add"), {date, text});
}
void BackendBridge::calendarRemove(quint64 id)
{
    call(QStringLiteral("Calendar1"), QStringLiteral("Remove"), {QVariant(id)});
}
void BackendBridge::calendarUpdate(quint64 id, const QString &date, const QString &title,
                                   const QString &start, const QString &end)
{
    call(QStringLiteral("Calendar1"), QStringLiteral("Update"),
         {QVariant(id), date, title, start, end});
}

void BackendBridge::remindersAdd(qint64 delayMs, const QString &text)
{
    call(QStringLiteral("Reminders1"), QStringLiteral("Add"), {QVariant(delayMs), text});
}
void BackendBridge::remindersDismiss(quint64 id)
{
    call(QStringLiteral("Reminders1"), QStringLiteral("Dismiss"), {QVariant(id)});
}

void BackendBridge::shelfAdd(const QStringList &uris)
{
    call(QStringLiteral("Shelf1"), QStringLiteral("Add"), {QVariant(uris)});
}
void BackendBridge::shelfRemove(const QString &uri)
{
    call(QStringLiteral("Shelf1"), QStringLiteral("Remove"), {uri});
}
void BackendBridge::shelfClear() { call(QStringLiteral("Shelf1"), QStringLiteral("Clear")); }
void BackendBridge::shelfRefresh() { call(QStringLiteral("Shelf1"), QStringLiteral("Refresh")); }

void BackendBridge::clipboardAddText(const QString &text, const QString &appId)
{
    call(QStringLiteral("Clipboard1"), QStringLiteral("AddText"), {text, appId});
}
void BackendBridge::clipboardRemove(quint64 id)
{
    call(QStringLiteral("Clipboard1"), QStringLiteral("Remove"), {QVariant(id)});
}
void BackendBridge::clipboardSetPinned(quint64 id, bool pinned)
{
    call(QStringLiteral("Clipboard1"), QStringLiteral("SetPinned"), {QVariant(id), QVariant(pinned)});
}
void BackendBridge::clipboardClear() { call(QStringLiteral("Clipboard1"), QStringLiteral("Clear")); }

void BackendBridge::clipboardPaste(quint64 id)
{
    if (m_demo || !QDBusConnection::sessionBus().isConnected())
        return;
    QDBusMessage msg = QDBusMessage::createMethodCall(
        kService, kPath, kRoot + QStringLiteral("Clipboard1"), QStringLiteral("GetText"));
    msg << QVariant(id);
    QDBusPendingCallWatcher *watcher = new QDBusPendingCallWatcher(
        QDBusConnection::sessionBus().asyncCall(msg), this);
    connect(watcher, &QDBusPendingCallWatcher::finished, this,
            [](QDBusPendingCallWatcher *w) {
                w->deleteLater();
                const QDBusReply<QString> reply = w->reply();
                if (reply.isValid())
                    QGuiApplication::clipboard()->setText(reply.value());
            });
}

void BackendBridge::notifyDismiss(quint64 id)
{
    call(QStringLiteral("Notify1"), QStringLiteral("Dismiss"), {QVariant(id)});
}
void BackendBridge::notifyClear() { call(QStringLiteral("Notify1"), QStringLiteral("Clear")); }
void BackendBridge::notifyMarkAllRead()
{
    call(QStringLiteral("Notify1"), QStringLiteral("MarkAllRead"));
}
void BackendBridge::setDoNotDisturb(bool on)
{
    call(QStringLiteral("Notify1"), QStringLiteral("SetDoNotDisturb"), {QVariant(on)});
}

void BackendBridge::volumeSetPercent(int percent)
{
    call(QStringLiteral("Volume1"), QStringLiteral("SetPercent"), {QVariant(percent)});
}
void BackendBridge::volumeSetMuted(bool muted)
{
    call(QStringLiteral("Volume1"), QStringLiteral("SetMuted"), {QVariant(muted)});
}
void BackendBridge::brightnessSetPercent(int percent)
{
    call(QStringLiteral("Brightness1"), QStringLiteral("SetPercent"), {QVariant(percent)});
}

void BackendBridge::requestUsage(const QString &range)
{
    if (m_demo) {
        // Demo payload mirrors the daemon's AppUsage1.Items shape exactly
        // (apps = array of {app_id, name, ms, share}; days = date->ms map).
        emit usageReady(QStringLiteral(
            "{\"range\":\"today\",\"total_ms\":14520000,"
            "\"days\":{\"2026-12-20\":14520000},"
            "\"apps\":["
            "{\"app_id\":\"firefox\",\"name\":\"Firefox\",\"ms\":6300000,\"share\":0.4337},"
            "{\"app_id\":\"org.kde.dolphin\",\"name\":\"Dolphin\",\"ms\":5220000,\"share\":0.3595},"
            "{\"app_id\":\"konsole\",\"name\":\"Konsole\",\"ms\":3000000,\"share\":0.2068}]}"));
        return;
    }
    QDBusMessage msg = QDBusMessage::createMethodCall(
        kService, kPath, kRoot + QStringLiteral("AppUsage1"), QStringLiteral("Items"));
    msg << range;
    QDBusPendingCallWatcher *watcher = new QDBusPendingCallWatcher(
        QDBusConnection::sessionBus().asyncCall(msg), this);
    connect(watcher, &QDBusPendingCallWatcher::finished, this,
            [this](QDBusPendingCallWatcher *w) {
                w->deleteLater();
                const QDBusReply<QString> reply = w->reply();
                if (reply.isValid())
                    emit usageReady(reply.value());
            });
}

void BackendBridge::usageClear()
{
    call(QStringLiteral("AppUsage1"), QStringLiteral("Clear"));
}

void BackendBridge::selfTestExit(int code)
{
    QCoreApplication::exit(code);
}

void BackendBridge::requestSamples()
{
    if (m_demo) {
        emit samplesReady(QStringLiteral(
            "{\"cpu_percent\":23.5,\"ram_used_mb\":6120,\"ram_total_mb\":15800,"
            "\"gpu_percent\":12,\"net_rx_bps\":184320,\"net_tx_bps\":22100,\"at_ms\":0}"));
        return;
    }
    QDBusMessage msg = QDBusMessage::createMethodCall(
        kService, kPath, kRoot + QStringLiteral("System1"), QStringLiteral("Samples"));
    QDBusPendingCallWatcher *watcher = new QDBusPendingCallWatcher(
        QDBusConnection::sessionBus().asyncCall(msg), this);
    connect(watcher, &QDBusPendingCallWatcher::finished, this,
            [this](QDBusPendingCallWatcher *w) {
                w->deleteLater();
                const QDBusReply<QString> reply = w->reply();
                if (reply.isValid())
                    emit samplesReady(reply.value());
            });
}

// ---------- demo simulator --------------------------------------------

void BackendBridge::demoTick()
{
    ++m_demoTick;
    static const char *songs[][3] = {
        {"Midnight Compiler", "The Kernel Panics", "Runtime"},
        {"Segfault Lullaby", "Null Pointers", "Heap of Love"},
        {"Wayland Waltz", "Compositor Choir", "Layer Shell"},
    };
    const auto &song = songs[(m_demoTick / 3) % 3];

    QJsonObject np{{"available", true},
                   {"identity", "Demo Player (simulated)"},
                   {"desktop_entry", "isle-demo"},
                   {"status", "Playing"},
                   {"title", song[0]},
                   {"artist", song[1]},
                   {"album", song[2]},
                   {"art_path", QJsonValue::Null},
                   {"length_us", 212000000LL},
                   {"position_us", static_cast<qint64>((m_demoTick % 3) * 4000000LL)},
                   {"sampled_at_ms", QDateTime::currentMSecsSinceEpoch()},
                   {"rate", 1.0},
                   {"can_go_next", true},
                   {"can_go_previous", true},
                   {"can_play_pause", true},
                   {"can_seek", true},
                   {"resting", false}};
    setIfChanged(m_nowPlaying, QString::fromUtf8(QJsonDocument(np).toJson(QJsonDocument::Compact)),
                 &BackendBridge::nowPlayingChanged);

    if (m_demoTick % 3 == 1) {
        QJsonArray lines{
            QJsonObject{{"time_ms", 0}, {"text", QString::fromUtf8("\u266a ") + song[0]}},
            QJsonObject{{"time_ms", 4000}, {"text", QString("by ") + song[1]}},
            QJsonObject{{"time_ms", 9000}, {"text", "simulated in demo mode"}},
            QJsonObject{{"time_ms", 15000}, {"text", "\u266a \u2026"}}};
        QJsonObject ly{{"track", song[0]}, {"status", "synced"}, {"lines", lines}};
        setIfChanged(m_lyrics, QString::fromUtf8(QJsonDocument(ly).toJson(QJsonDocument::Compact)),
                     &BackendBridge::lyricsChanged);
    }

    if (m_demoTick % 5 == 2) {
        QJsonObject note{{"id", static_cast<qint64>(m_demoTick)},
                         {"app", "demo"},
                         {"app_icon", "dialog-information"},
                         {"summary", "Simulated notification"},
                         {"body", QString("Demo event #%1 \u2014 real mode shows your apps' notifications.")
                                      .arg(m_demoTick)},
                         {"actions", QJsonArray{}},
                         {"at_ms", QDateTime::currentMSecsSinceEpoch()},
                         {"read", false}};
        QJsonArray items{note};
        setIfChanged(m_notifications,
                     QString::fromUtf8(QJsonDocument(items).toJson(QJsonDocument::Compact)),
                     &BackendBridge::notificationsChanged);
        emit alert(QStringLiteral("notification"), note["summary"].toString(),
                   note["body"].toString(), QStringLiteral("demo"));
    }

    QJsonObject vol{{"available", true},
                    {"percent", static_cast<int>(30 + (m_demoTick * 7) % 50)},
                    {"muted", false},
                    {"sink_name", "demo-sink"}};
    setIfChanged(m_volume, QString::fromUtf8(QJsonDocument(vol).toJson(QJsonDocument::Compact)),
                 &BackendBridge::volumeChanged);

    QJsonObject bat{{"percent", static_cast<int>(40 + (m_demoTick * 3) % 55)},
                    {"plugged", m_demoTick % 7 < 3},
                    {"charging", m_demoTick % 7 < 3}};
    QJsonObject sys{{"battery", bat},
                    {"network", QJsonObject{{"connected", true},
                                            {"connection", "Demo Network (simulated)"},
                                            {"name", "Demo Network (simulated)"}}},
                    {"bluetooth", QJsonArray{QJsonObject{{"path", "/demo/headphones"},
                                                          {"name", "Demo Buds"},
                                                          {"icon", "audio-headphones"},
                                                          {"battery", 72},
                                                          {"connected", true}}}},
                    {"camera_in_use", false},
                    {"fullscreen", false}};
    setIfChanged(m_system, QString::fromUtf8(QJsonDocument(sys).toJson(QJsonDocument::Compact)),
                 &BackendBridge::systemChanged);

    QJsonObject br{{"available", true}, {"percent", 55}, {"device", "demo-backlight"}};
    setIfChanged(m_brightness,
                 QString::fromUtf8(QJsonDocument(br).toJson(QJsonDocument::Compact)),
                 &BackendBridge::brightnessChanged);
}
