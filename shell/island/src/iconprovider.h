// SPDX-License-Identifier: GPL-3.0-or-later
// Isle KDE — system theme icon provider for QML `image://icon/<name>` URLs.
// A plain QGuiApplication registers no such provider (Kirigami/KDeclarative do
// that in KDE apps); this resolves names through the freedesktop icon theme
// (Breeze on KDE) and degrades silently to an empty image.
#pragma once

#include <QIcon>
#include <QImage>
#include <QQuickImageProvider>

class IconProvider : public QQuickImageProvider
{
public:
    IconProvider()
        : QQuickImageProvider(QQuickImageProvider::Image)
    {
    }

    QImage requestImage(const QString &id, QSize *size,
                        const QSize &requestedSize) override
    {
        const int w = requestedSize.width() > 0 ? requestedSize.width() : 64;
        const int h = requestedSize.height() > 0 ? requestedSize.height() : 64;
        QIcon icon = QIcon::fromTheme(id);
        if (icon.isNull())
            return QImage(); // silent empty — never error-spam the console
        const QImage img = icon.pixmap(w, h).toImage();
        if (size)
            *size = img.size();
        return img;
    }
};
