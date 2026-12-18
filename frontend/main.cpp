#include "SystemMonitor.h"

#include <QGuiApplication>
#include <QQuickStyle>
#include <QTemporaryDir>
#include <QSettings>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQmlError>
#include <QTimer>
#include <QStringList>
#include <QVariant>
#include <QDebug>

int main(int argc, char *argv[])
{
    QGuiApplication app(argc, argv);
    QGuiApplication::setOrganizationName("MizzyManager");
    QGuiApplication::setOrganizationDomain("mizzy-manager");
    QGuiApplication::setApplicationName("Mizzy Manager Evolution 2.0");

    const bool smokeTest = app.arguments().contains(QStringLiteral("--smoke-test"));
    QQuickStyle::setStyle(QStringLiteral("Basic"));
    QTemporaryDir smokeSettings;
    if (smokeTest) {
        if (!smokeSettings.isValid())
            return 5;
        QSettings::setDefaultFormat(QSettings::IniFormat);
        QSettings::setPath(QSettings::IniFormat, QSettings::UserScope, smokeSettings.path());
        QSettings seed;
        seed.setValue(QStringLiteral("Interface/samplingInterval"), 750);
        seed.setValue(QStringLiteral("Interface/accentChoice"), QStringLiteral("Invalid"));
        seed.setValue(QStringLiteral("Interface/showCharts"), false);
        seed.sync();
        if (seed.status() != QSettings::NoError)
            return 5;
    }
    bool qmlWarnings = false;
    SystemMonitor monitor;
    QQmlApplicationEngine engine;
    engine.rootContext()->setContextProperty("systemMonitor", &monitor);
    QObject::connect(&engine, &QQmlApplicationEngine::warnings, &app,
                     [&](const QList<QQmlError> &warnings) {
        if (!warnings.isEmpty()) {
            qmlWarnings = true;
            if (smokeTest) {
                for (const auto &warning : warnings)
                    qWarning().noquote() << warning.toString();
            }
        }
    });
    engine.loadFromModule("MizzyManager", "Main");

    if (engine.rootObjects().isEmpty())
        return 1;

    if (smokeTest) {
        const QStringList pages = {"Overview", "Performance", "Hardware", "Storage",
                                   "Disk activity", "Network", "Processes", "Sensors",
                                   "Live metrics", "CPU cores", "GPU", "Cooling", "USB",
                                   "Displays", "Gaming", "Wireless", "Diagnostics", "Settings"};
        auto *root = engine.rootObjects().first();
        qsizetype nextPage = 0;
        int phase = 0;
        QTimer poll;
        QObject::connect(&poll, &QTimer::timeout, &app, [&] {
            if (!monitor.live())
                return;
            if (nextPage == pages.size()) {
                if (phase == 0) {
                    if (monitor.samplingInterval() != 1000 ||
                        root->property("showOverviewCharts").toBool() ||
                        root->property("accent").toString() != QStringLiteral("#cba6f7") ||
                        !QMetaObject::invokeMethod(root, "applyInterval", Q_ARG(QVariant, QVariant(500)))) {
                        app.exit(6);
                        return;
                    }
                    ++phase;
                    return;
                }
                if (phase == 1) {
                    if (monitor.samplingInterval() != 500 ||
                        !QMetaObject::invokeMethod(root, "restoreDefaults")) {
                        app.exit(7);
                        return;
                    }
                    ++phase;
                    return;
                }
                if (monitor.samplingInterval() != 1000 || !root->property("showOverviewCharts").toBool()) {
                    app.exit(8);
                    return;
                }
                app.exit(qmlWarnings ? 4 : 0);
                return;
            }
            if (nextPage > 0 && pages.at(nextPage - 1) == QStringLiteral("Gaming") &&
                !monitor.hasGamingActivity()) {
                qWarning() << "Missing gaming_activity array from bundled collector";
                app.exit(9);
                return;
            }
            const auto page = pages.at(nextPage++);
            qInfo().noquote() << "Smoke page:" << page;
            if (!root->setProperty("activePage", QVariant(page)) ||
                root->property("activePage").toString() != page)
                app.exit(3);
        });
        poll.start(100);
        QTimer::singleShot(30000, &app, [&app] { app.exit(2); });
        return app.exec();
    }

    return app.exec();
}
