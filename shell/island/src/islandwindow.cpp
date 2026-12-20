// SPDX-License-Identifier: GPL-3.0-or-later
#include "islandwindow.h"

#include "backendbridge.h"
#include "settingsstore.h"

#include <LayerShellQt/Window>
#include <QDir>
#include <QQmlContext>
#include <QStandardPaths>
#include <QTimer>

#ifdef HAVE_KWAYLAND
#include <KWayland/Client/blur.h>
#include <KWayland/Client/connection_thread.h>
#include <KWayland/Client/surface.h>
#endif

IslandWindow::IslandWindow(QScreen *screen, BackendBridge *backend, SettingsStore *settings,
                           bool demo, QObject *parent)
    : QObject(parent)
    , m_screen(screen)
    , m_backend(backend)
    , m_settings(settings)
    , m_demo(demo)
{
    m_engine = new QQmlApplicationEngine(this);
    m_engine->rootContext()->setContextProperty(QStringLiteral("backend"), m_backend);
    m_engine->rootContext()->setContextProperty(QStringLiteral("settingsStore"), m_settings);

    const QString qmlDir = QStringLiteral(ISLE_QML_DIR);
    m_engine->load(QUrl::fromLocalFile(qmlDir + QStringLiteral("/IslandRoot.qml")));
    if (m_engine->rootObjects().isEmpty()) {
        // Installed layout fallback: <prefix>/share/isle-kde/qml
        const QString fallback =
            QStandardPaths::locate(QStandardPaths::GenericDataLocation,
                                   QStringLiteral("isle-kde/qml/IslandRoot.qml"));
        if (!fallback.isEmpty())
            m_engine->load(QUrl::fromLocalFile(fallback));
    }
    if (m_engine->rootObjects().isEmpty()) {
        qFatal("isle-island: failed to load IslandRoot.qml");
        return;
    }

    auto *root = qobject_cast<QQuickWindow *>(m_engine->rootObjects().first());
    if (!root) {
        qFatal("isle-island: root object is not a Window");
        return;
    }
    m_window = root;
    m_window->setScreen(m_screen);
    connect(m_settings, &SettingsStore::valuesChanged, this, &IslandWindow::applyShellProperties);
    connect(m_screen, &QScreen::geometryChanged, this, [this]() { applyShellProperties(); });

    // QML asks for page opens (alerts, shortcuts).
    if (auto *obj = m_engine->rootObjects().first()) {
        connect(obj, SIGNAL(openRequested(QString)), this, SIGNAL(openRequested(QString)));
        connect(obj, SIGNAL(closeRequested()), this, SIGNAL(closeRequested()));
    }

    applyShellProperties();
    m_window->show();
    // Blur attach needs the wl_surface to exist — one frame later is safe.
    QTimer::singleShot(0, this, [this]() { attachBlurBehind(); });
}

void IslandWindow::applyShellProperties()
{
    if (!m_window)
        return;
    // Force platform window creation before touching layer-shell state.
    m_window->winId();
    auto *ls = LayerShellQt::Window::get(m_window);
    if (!ls)
        return;

    const QVariantMap appearance = m_settings->value(QStringLiteral("appearance")).toMap();
    const QString shape = appearance.value(QStringLiteral("shape")).toString();
    const int hang = appearance.value(QStringLiteral("hang")).toInt();
    const int marginTop = appearance.value(QStringLiteral("margin_top_px")).toInt();

    ls->setLayer(LayerShellQt::Window::LayerTop);
    ls->setExclusiveZone(0); // never steal panel space (coexistence invariant)
    ls->setKeyboardInteractivity(LayerShellQt::Window::KeyboardInteractivityOnDemand);
    // Screen: layer-shell-qt 6.3 defaults to ScreenFromQWindow (we already call
    // QWindow::setScreen); the explicit setScreen() API only exists in 6.6+.

    // Notch: joined to the top edge, full width with side anchors; pill floats.
    const int margin = shape == QStringLiteral("pill") ? 8 : 0;
    ls->setAnchors(LayerShellQt::Window::Anchors(LayerShellQt::Window::AnchorTop)
                   | LayerShellQt::Window::AnchorLeft
                   | LayerShellQt::Window::AnchorRight);
    ls->setMargins(QMargins(margin, marginTop + margin + hang, margin, 0));
}

void IslandWindow::attachBlurBehind()
{
#ifdef HAVE_KWAYLAND
    if (!m_window)
        return;
    const QVariantMap appearance = m_settings->value(QStringLiteral("appearance")).toMap();
    const QString look = appearance.value(QStringLiteral("look")).toString();
    if (look == QStringLiteral("black"))
        return; // opaque look: no blur requested

    auto *conn = KWayland::Client::ConnectionThread::fromApplication(this);
    if (!conn)
        return;
    auto *registry = new KWayland::Client::Registry(this);
    registry->create(conn);
    registry->setup();
    connect(registry, &KWayland::Client::Registry::blurAnnounced, this,
            [this, registry](quint32 name, quint32 version) {
                auto *blurManager = registry->createBlurManager(name, version, this);
                if (!blurManager)
                    return;
                auto *surface = KWayland::Client::Surface::fromWindow(m_window);
                if (!surface)
                    return;
                auto *blur = blurManager->createBlur(surface, surface);
                if (!blur)
                    return;
                blur->setRegion(blurManager->createRegion(QRegion(0, 0, 16384, 16384), blur));
                blur->commit();
            });
#else
    // Capability degradation: flat translucency (documented in docs/motion-design.md §3).
#endif
}
