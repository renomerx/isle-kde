// SPDX-License-Identifier: GPL-3.0-or-later
// Isle KDE — the D-Bus backend bridge. Talks to `isled`
// (io.github.renomerx.isle.Daemon) and mirrors its JSON properties into QML.
// In demo mode it drives the same properties with simulated events and makes
// no D-Bus connections at all.
#pragma once

#include <QDBusConnection>
#include <QObject>
#include <QTimer>
#include <QVariantMap>

class BackendBridge : public QObject
{
    Q_OBJECT
    Q_PROPERTY(bool demo READ demo CONSTANT)
    Q_PROPERTY(bool daemonRunning READ daemonRunning NOTIFY daemonRunningChanged)
    Q_PROPERTY(bool notificationsDnd READ notificationsDnd NOTIFY notificationsDndChanged)
    Q_PROPERTY(QString nowPlaying READ nowPlaying NOTIFY nowPlayingChanged)
    Q_PROPERTY(QString lyrics READ lyrics NOTIFY lyricsChanged)
    Q_PROPERTY(QString players READ players NOTIFY playersChanged)
    Q_PROPERTY(QString pomodoro READ pomodoro NOTIFY pomodoroChanged)
    Q_PROPERTY(QString todo READ todo NOTIFY todoChanged)
    Q_PROPERTY(QString calendar READ calendar NOTIFY calendarChanged)
    Q_PROPERTY(QString shelf READ shelf NOTIFY shelfChanged)
    Q_PROPERTY(QString clipboard READ clipboard NOTIFY clipboardChanged)
    Q_PROPERTY(QString reminders READ reminders NOTIFY remindersChanged)
    Q_PROPERTY(QString system READ system NOTIFY systemChanged)
    Q_PROPERTY(QString notifications READ notifications NOTIFY notificationsChanged)
    Q_PROPERTY(QString volume READ volume NOTIFY volumeChanged)
    Q_PROPERTY(QString brightness READ brightness NOTIFY brightnessChanged)
public:
    explicit BackendBridge(bool demo, QObject *parent = nullptr);

    bool demo() const { return m_demo; }
    bool daemonRunning() const { return m_daemonRunning; }
    bool notificationsDnd() const { return m_notificationsDnd; }
    QString nowPlaying() const { return m_nowPlaying; }
    QString lyrics() const { return m_lyrics; }
    QString players() const { return m_players; }
    QString pomodoro() const { return m_pomodoro; }
    QString todo() const { return m_todo; }
    QString calendar() const { return m_calendar; }
    QString shelf() const { return m_shelf; }
    QString clipboard() const { return m_clipboard; }
    QString reminders() const { return m_reminders; }
    QString system() const { return m_system; }
    QString notifications() const { return m_notifications; }
    QString volume() const { return m_volume; }
    QString brightness() const { return m_brightness; }

    // --- Media ---
    Q_INVOKABLE void playPause();
    Q_INVOKABLE void next();
    Q_INVOKABLE void previous();
    Q_INVOKABLE void seek(qint64 positionUs);
    Q_INVOKABLE void setWatching(bool watching);
    Q_INVOKABLE void setLyricsEnabled(bool enabled);
    Q_INVOKABLE void choosePlayer(const QString &name);
    Q_INVOKABLE void dismissPlayer();
    Q_INVOKABLE void raisePlayer();

    // --- Pomodoro ---
    Q_INVOKABLE void pomodoroStart();
    Q_INVOKABLE void pomodoroPause();
    Q_INVOKABLE void pomodoroStop();
    Q_INVOKABLE void pomodoroSkip();
    Q_INVOKABLE void pomodoroConfig(const QString &json);

    // --- Todo / calendar / reminders ---
    Q_INVOKABLE void todoAdd(const QString &text);
    Q_INVOKABLE void todoSetDone(quint64 id, bool done);
    Q_INVOKABLE void todoRemove(quint64 id);
    Q_INVOKABLE void todoClearDone();
    Q_INVOKABLE void calendarAdd(const QString &date, const QString &text);
    Q_INVOKABLE void calendarRemove(quint64 id);
    Q_INVOKABLE void calendarUpdate(quint64 id, const QString &date, const QString &title,
                                    const QString &start, const QString &end);
    Q_INVOKABLE void remindersAdd(qint64 delayMs, const QString &text);
    Q_INVOKABLE void remindersDismiss(quint64 id);

    // --- Shelf / clipboard ---
    Q_INVOKABLE void shelfAdd(const QStringList &uris);
    Q_INVOKABLE void shelfRemove(const QString &uri);
    Q_INVOKABLE void shelfClear();
    Q_INVOKABLE void shelfRefresh();
    Q_INVOKABLE void clipboardAddText(const QString &text, const QString &appId);
    Q_INVOKABLE void clipboardRemove(quint64 id);
    Q_INVOKABLE void clipboardSetPinned(quint64 id, bool pinned);
    Q_INVOKABLE void clipboardClear();
    Q_INVOKABLE void clipboardPaste(quint64 id); // GetText + set system clipboard

    // --- Notifications ---
    Q_INVOKABLE void notifyDismiss(quint64 id);
    Q_INVOKABLE void notifyClear();
    Q_INVOKABLE void notifyMarkAllRead();
    Q_INVOKABLE void setDoNotDisturb(bool on);

    // --- Volume / brightness ---
    Q_INVOKABLE void volumeSetPercent(int percent);
    Q_INVOKABLE void volumeSetMuted(bool muted);
    Q_INVOKABLE void brightnessSetPercent(int percent);

    // --- Misc ---
    Q_INVOKABLE void requestSamples();          // System page (on demand only)
    Q_INVOKABLE void requestUsage(const QString &range); // today|week|month
    Q_INVOKABLE void usageClear();
    Q_INVOKABLE void selfTestExit(int code);    // CI self-test: quit with status
    Q_INVOKABLE void refreshAll();

signals:
    void daemonRunningChanged();
    void notificationsDndChanged();
    void nowPlayingChanged();
    void lyricsChanged();
    void playersChanged();
    void pomodoroChanged();
    void todoChanged();
    void calendarChanged();
    void shelfChanged();
    void clipboardChanged();
    void remindersChanged();
    void systemChanged();
    void notificationsChanged();
    void volumeChanged();
    void brightnessChanged();
    void samplesReady(const QString &json);
    void usageReady(const QString &json);
    void alert(const QString &kind, const QString &title, const QString &body, const QString &value);
    void reminderDue(quint64 id, const QString &text);
    void phaseFinished(const QString &finished, const QString &next);

private slots:
    void onPropertiesChanged(const QString &iface, const QVariantMap &changed,
                             const QStringList &invalidated);
    void onIncoming(const QString &json);
    void onClosed(qulonglong id, const QString &reason);
    void onReminderDue(qulonglong id, const QString &text);
    void onPhaseFinished(const QString &finished, const QString &next);
    void onVolumeChanged(const QString &json);
    void onBrightnessChanged(const QString &json);
    void onNameOwnerChanged(const QString &name, const QString &oldOwner,
                            const QString &newOwner);

    // Internal JSON setters (used by getProp).
    void setDndJson(const QString &json);
    void setNowPlayingJson(const QString &json);
    void setLyricsJson(const QString &json);
    void setPlayersJson(const QString &json);
    void setPomodoroJson(const QString &json);
    void setTodoJson(const QString &json);
    void setCalendarJson(const QString &json);
    void setShelfJson(const QString &json);
    void setClipboardJson(const QString &json);
    void setRemindersJson(const QString &json);
    void setSystemJson(const QString &json);
    void setNotificationsJson(const QString &json);
    void setVolumeJson(const QString &json);
    void setBrightnessJson(const QString &json);

private:
    void ensureConnected();
    void call(const QString &iface, const QString &method, const QVariantList &args = {});
    void getProp(const QString &iface, const QString &name,
                 void (BackendBridge::*setter)(const QString &));
    void setIfChanged(QString &target, const QString &value,
                      void (BackendBridge::*signal)());

    void demoTick();

    bool m_demo;
    bool m_daemonRunning = false;
    bool m_notificationsDnd = false;
    QString m_nowPlaying, m_lyrics, m_players, m_pomodoro, m_todo, m_calendar;
    QString m_shelf, m_clipboard, m_reminders, m_system, m_notifications;
    QString m_volume, m_brightness;

    QTimer m_demoTimer;
    quint64 m_demoTick = 0;
    bool m_connected = false;
};
