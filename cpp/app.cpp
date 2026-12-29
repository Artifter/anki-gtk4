#include "app.h"

#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QUrl>
#include <QtWebEngineQuick/qtwebenginequickglobal.h>

std::int32_t run_app()
{
    // Must happen before the application object exists.
    QtWebEngineQuick::initialize();

    static int argc = 1;
    static char name[] = "anki-qt";
    static char *argv[] = { name, nullptr };
    QGuiApplication app(argc, argv);
    app.setApplicationName(QStringLiteral("Anki Qt"));

    QQmlApplicationEngine engine;
    QObject::connect(
        &engine, &QQmlApplicationEngine::objectCreationFailed, &app,
        []() { QCoreApplication::exit(1); }, Qt::QueuedConnection);
    engine.load(QUrl(QStringLiteral("qrc:/qt/qml/AnkiQt/qml/Main.qml")));
    return app.exec();
}
