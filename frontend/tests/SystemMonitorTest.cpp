#include <QCoreApplication>
#include "SystemMonitor.h"
#include <QtTest/QtTest>

class SystemMonitorTest : public QObject
{
    Q_OBJECT
private slots:
    void samplingIntervalBounds()
    {
        SystemMonitor monitor;
        QSignalSpy spy(&monitor, &SystemMonitor::samplingIntervalChanged);
        QCOMPARE(monitor.samplingInterval(), 1000);
        monitor.setSamplingInterval(1000);
        QCOMPARE(spy.count(), 0);
        monitor.setSamplingInterval(1);
        QCOMPARE(monitor.samplingInterval(), 500);
        monitor.setSamplingInterval(60000);
        QCOMPARE(monitor.samplingInterval(), 3000);
        QCOMPARE(spy.count(), 2);
        monitor.consumeLine(R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"memory_used_bytes":50,"process_count":3})");
        QCOMPARE(monitor.m_watchdog.interval(), 9000);
    }

    void restartUsesLatestIntervalAndOriginalProgram()
    {
        SystemMonitor monitor;
        QSignalSpy started(&monitor.m_process, &QProcess::started);
        const auto program = QCoreApplication::applicationFilePath();
        monitor.start(program);
        QTRY_COMPARE(started.count(), 1);
        monitor.consumeLine(R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"memory_used_bytes":50,"process_count":3})");
        monitor.setSamplingInterval(500);
        monitor.setSamplingInterval(2000);
        monitor.reconnect();
        QVERIFY(monitor.m_restarting);
        QVERIFY(!monitor.live());
        QTRY_COMPARE(started.count(), 2);
        QCOMPARE(monitor.m_process.program(), program);
        QCOMPARE(monitor.m_process.arguments().last(), QStringLiteral("2000"));
        QVERIFY(monitor.cpuHistory().isEmpty());
        QVERIFY(monitor.m_arrivals.isEmpty());
        QVERIFY(!monitor.m_killTimeout.isActive());
        QVERIFY(!monitor.m_restarting);
        monitor.stop();
    }

    void stopCancelsPendingRestart()
    {
        SystemMonitor monitor;
        monitor.start(QCoreApplication::applicationFilePath());
        QTRY_COMPARE(monitor.m_process.state(), QProcess::Running);
        monitor.reconnect();
        monitor.stop();
        QVERIFY(!monitor.m_restart.isActive());
        QVERIFY(!monitor.m_killTimeout.isActive());
        QVERIFY(!monitor.m_restarting);
        QCOMPARE(monitor.m_process.state(), QProcess::NotRunning);
    }

    void gamingActivityIsOptionalAndReplaced()
    {
        SystemMonitor monitor;
        const QByteArray base = R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"memory_used_bytes":50,"process_count":3)";
        monitor.consumeLine(base + R"(,"gaming_activity":[null,{},{"category":"Game","title":"Test","instances":1,"cpu_percent":180,"memory_bytes":100,"longest_runtime_seconds":35}]})");
        QVERIFY(monitor.hasGamingActivity());
        QCOMPARE(monitor.gamingActivity().size(), qsizetype(1));
        QCOMPARE(monitor.gamingActivity().first().toMap().value("cpu_percent").toDouble(), 180.0);
        monitor.consumeLine(base + R"(,"gaming_activity":[]})");
        QVERIFY(monitor.hasGamingActivity());
        QVERIFY(monitor.gamingActivity().isEmpty());
        monitor.consumeLine(base + "}");
        QVERIFY(!monitor.hasGamingActivity());
        QVERIFY(monitor.gamingActivity().isEmpty());
    }

    void validSnapshot()
    {
        SystemMonitor monitor;
        monitor.consumeLine(R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"memory_used_bytes":50,"process_count":3})");
        QCOMPARE(monitor.cpuPercent(), 25.0);
        QCOMPARE(monitor.memoryPercent(), 50.0);
        QCOMPARE(monitor.processCount(), QStringLiteral("3"));
    }

    void rejectsInvalidSnapshots()
    {
        SystemMonitor monitor;
        QSignalSpy spy(&monitor, &SystemMonitor::metricsChanged);
        const QList<QByteArray> invalid = {
            "not JSON",
            R"({"schema_version":2})",
            R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"process_count":3})",
            R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"memory_used_bytes":"50","process_count":3})",
            R"({"schema_version":1,"cpu_usage_percent":101,"memory_total_bytes":100,"memory_used_bytes":50,"process_count":3})",
            R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"memory_used_bytes":101,"process_count":3})",
            QByteArray(1024 * 1024 + 1, 'x')
        };
        for (const auto &line : invalid) {
            monitor.consumeLine(line);
            QVERIFY(monitor.status().contains(QStringLiteral("protocol error")));
        }
        QCOMPARE(spy.count(), 0);
    }

    void fragmentedAndOversizedFrames()
    {
        SystemMonitor monitor;
        QSignalSpy spy(&monitor, &SystemMonitor::metricsChanged);
        const QByteArray valid = R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"memory_used_bytes":50,"process_count":3})";
        monitor.consumeBytes(valid.left(20));
        QCOMPARE(spy.count(), 0);
        monitor.consumeBytes(valid.mid(20) + "\n");
        QCOMPARE(spy.count(), 1);
        monitor.consumeBytes(QByteArray(1024 * 1024 + 1, 'x'));
        QVERIFY(monitor.m_buffer.isEmpty());
        monitor.consumeBytes(valid + "\n");
        QCOMPARE(spy.count(), 1);
        monitor.consumeBytes(valid + "\n" + valid + "\n");
        QCOMPARE(spy.count(), 3);
    }

    void optionalTelemetryAndFreshness()
    {
        SystemMonitor monitor;
        QVERIFY(!monitor.live());
        monitor.consumeLine(R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"memory_used_bytes":50,"process_count":3,"collection_duration_ms":12.5,"capabilities":[{"module":"gpu","support":"partial"}]})");
        QVERIFY(monitor.live());
        QCOMPARE(monitor.collectionDurationMs(), 12.5);
        QCOMPARE(monitor.capabilities().size(), qsizetype(1));
        monitor.consumeLine("invalid");
        QVERIFY(!monitor.live());
        monitor.consumeLine(R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"memory_used_bytes":50,"process_count":3})");
        QVERIFY(monitor.live());
        QCOMPARE(monitor.collectionDurationMs(), -1.0);
        QVERIFY(monitor.capabilities().isEmpty());
        monitor.stop();
        QVERIFY(!monitor.live());
    }

    void extendedTelemetry()
    {
        SystemMonitor monitor;
        monitor.consumeLine(R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"memory_used_bytes":50,"process_count":3,"platform":{"architecture":"x86_64"},"cpu_frequency_mhz":[3500,3600],"block_devices":[{"name":"sda","busy_percent":null}],"hardware_metrics":[{"source":"gpu","label":"Load","value":42,"unit":"percent"}]})");
        QCOMPARE(monitor.platformDetails().value(QStringLiteral("architecture")).toString(), QStringLiteral("x86_64"));
        QCOMPARE(monitor.cpuFrequency().size(), qsizetype(2));
        QCOMPARE(monitor.blockDevices().size(), qsizetype(1));
        QCOMPARE(monitor.hardwareMetrics().size(), qsizetype(1));
        monitor.consumeLine(R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"memory_used_bytes":50,"process_count":3})");
        QVERIFY(monitor.platformDetails().isEmpty());
        QVERIFY(monitor.cpuFrequency().isEmpty());
        QVERIFY(monitor.blockDevices().isEmpty());
        QVERIFY(monitor.hardwareMetrics().isEmpty());
    }

    void diskHistoryIsBoundedAndCleared()
    {
        SystemMonitor monitor;
        const QByteArray frame = R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"memory_used_bytes":50,"process_count":3,"block_devices":[{"name":"sda","busy_percent":42,"read_bytes_per_second":1024,"write_bytes_per_second":null}]})";
        for (int i = 0; i < 75; ++i)
            monitor.consumeLine(frame);
        const auto samples = monitor.diskHistory().value(QStringLiteral("sda")).toList();
        QCOMPARE(samples.size(), qsizetype(60));
        QCOMPARE(samples.last().toDouble(), 42.0);
        const auto rates = monitor.diskRateHistory().value(QStringLiteral("sda")).toMap();
        QCOMPARE(rates.value(QStringLiteral("read_bytes_per_second")).toList().size(), qsizetype(60));
        QCOMPARE(rates.value(QStringLiteral("read_bytes_per_second")).toList().last().toDouble(), 1024.0);
        QVERIFY(rates.value(QStringLiteral("write_bytes_per_second")).toList().last().isNull());
        monitor.consumeLine(R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"memory_used_bytes":50,"process_count":3})");
        QVERIFY(monitor.diskHistory().isEmpty());
        QVERIFY(monitor.diskRateHistory().isEmpty());
    }

    void collectorCountersAndTimeSpan()
    {
        SystemMonitor monitor;
        const QByteArray base = R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"memory_used_bytes":50,"process_count":3)";
        monitor.consumeLine(base + R"(,"collector_cpu_percent":0,"collector_memory_bytes":1572864})");
        QCOMPARE(monitor.collectorCpu(), 0.0);
        QCOMPARE(monitor.collectorMemoryMiB(), 1.5);
        QCOMPARE(monitor.historySeconds(), 0.0);
        monitor.consumeLine("invalid");
        QCOMPARE(monitor.m_arrivals.size(), qsizetype(1));
        monitor.consumeLine(base + R"(,"collector_cpu_percent":-3,"collector_memory_bytes":null})");
        QCOMPARE(monitor.collectorCpu(), -1.0);
        QCOMPARE(monitor.collectorMemoryMiB(), -1.0);
        QCOMPARE(monitor.m_arrivals.size(), qsizetype(2));
        monitor.m_arrivals = {100, 2350};
        QCOMPARE(monitor.historySeconds(), 2.25);
    }

    void historyIsBounded()
    {
        SystemMonitor monitor;
        for (int i = 0; i < 75; ++i)
            monitor.consumeLine(R"({"schema_version":1,"cpu_usage_percent":25,"memory_total_bytes":100,"memory_used_bytes":50,"process_count":3})");
        QCOMPARE(monitor.m_arrivals.size(), qsizetype(60));
        QCOMPARE(monitor.cpuHistory().size(), qsizetype(60));
        QCOMPARE(monitor.memoryHistory().size(), qsizetype(60));
    }
};

int main(int argc, char **argv)
{
    QCoreApplication app(argc, argv);
    // Stand in for a long-running collector without a shell or external binary.
    if (app.arguments().value(1) == QStringLiteral("--watch")) {
        QTimer::singleShot(10000, &app, &QCoreApplication::quit);
        return app.exec();
    }
    SystemMonitorTest tests;
    return QTest::qExec(&tests, argc, argv);
}
#include "SystemMonitorTest.moc"
