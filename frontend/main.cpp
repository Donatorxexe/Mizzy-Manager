#include "SystemMonitor.h"

#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QTimer>

int main(int argc, char *argv[])
{
    QGuiApplication app(argc, argv);
    QGuiApplication::setOrganizationName("MizzyManager");
    QGuiApplication::setOrganizationDomain("mizzy-manager");
    QGuiApplication::setApplicationName("Mizzy Manager Evolution 2.0");

    SystemMonitor monitor;
    QQmlApplicationEngine engine;
    engine.rootContext()->setContextProperty("systemMonitor", &monitor);
    engine.loadFromModule("MizzyManager", "Main");

    if (engine.rootObjects().isEmpty())
        return 1;

    if (app.arguments().contains(QStringLiteral("--smoke-test"))) {
        QTimer poll;
        QObject::connect(&poll, &QTimer::timeout, &app, [&] {
            if (monitor.live())
                app.exit(0);
        });
        poll.start(100);
        QTimer::singleShot(15000, &app, [&app] { app.exit(2); });
        return app.exec();
    }

    return app.exec();
}
