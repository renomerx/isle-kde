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
        QImage img = icon.isNull() ? QImage() : icon.pixmap(w, h).toImage();
        if (img.isNull()) {
            // 1×1 transparent instead of a null image — a null return makes
            // QML Image log "Failed to get image from provider" forever.
            img = QImage(1, 1, QImage::Format_ARGB32_Premultiplied);
            img.fill(Qt::transparent);
        }
        if (size)
            *size = img.size();
        return img;
    }
};
