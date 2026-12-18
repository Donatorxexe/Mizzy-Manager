#pragma once

#include <QElapsedTimer>
#include <QList>
#include <QObject>
#include <QProcess>
#include <QString>
#include <QVariantList>
#include <QVariantMap>
#include <QTimer>

class SystemMonitor final : public QObject
{
    Q_OBJECT
    Q_PROPERTY(int samplingInterval READ samplingInterval NOTIFY samplingIntervalChanged)
    Q_PROPERTY(bool live READ live NOTIFY statusChanged)
    Q_PROPERTY(double collectorCpu READ collectorCpu NOTIFY metricsChanged)
    Q_PROPERTY(double collectorMemoryMiB READ collectorMemoryMiB NOTIFY metricsChanged)
    Q_PROPERTY(double historySeconds READ historySeconds NOTIFY metricsChanged)
    Q_PROPERTY(double collectionDurationMs READ collectionDurationMs NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList capabilities READ capabilities NOTIFY metricsChanged)
    Q_PROPERTY(QString status READ status NOTIFY statusChanged)
    Q_PROPERTY(QString cpuUsage READ cpuUsage NOTIFY metricsChanged)
    Q_PROPERTY(QString memoryUsage READ memoryUsage NOTIFY metricsChanged)
    Q_PROPERTY(QString processCount READ processCount NOTIFY metricsChanged)
    Q_PROPERTY(QString platform READ platform NOTIFY metricsChanged)
    Q_PROPERTY(QString hostname READ hostname NOTIFY metricsChanged)

    Q_PROPERTY(QVariantList cpuHistory READ cpuHistory NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList memoryHistory READ memoryHistory NOTIFY metricsChanged)
    Q_PROPERTY(double cpuPercent READ cpuPercent NOTIFY metricsChanged)
    Q_PROPERTY(double memoryPercent READ memoryPercent NOTIFY metricsChanged)
    Q_PROPERTY(QVariantMap platformDetails READ platformDetails NOTIFY metricsChanged)
    Q_PROPERTY(QVariantMap diskRateHistory READ diskRateHistory NOTIFY metricsChanged)
    Q_PROPERTY(QVariantMap diskHistory READ diskHistory NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList blockDevices READ blockDevices NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList cpuFrequency READ cpuFrequency NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList hardwareMetrics READ hardwareMetrics NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList disks READ disks NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList networks READ networks NOTIFY metricsChanged)
    Q_PROPERTY(QString cpuBrand READ cpuBrand NOTIFY metricsChanged)
    Q_PROPERTY(QString kernel READ kernel NOTIFY metricsChanged)
    Q_PROPERTY(QString uptime READ uptime NOTIFY metricsChanged)
    Q_PROPERTY(QString swapUsage READ swapUsage NOTIFY metricsChanged)
    Q_PROPERTY(int cpuCount READ cpuCount NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList processes READ processes NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList sensors READ sensors NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList coreUsage READ coreUsage NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList gpu READ gpu NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList usb READ usb NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList displays READ displays NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList cooling READ cooling NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList gamingActivity READ gamingActivity NOTIFY metricsChanged)
    Q_PROPERTY(bool hasGamingActivity READ hasGamingActivity NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList gaming READ gaming NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList wireless READ wireless NOTIFY metricsChanged)
    Q_PROPERTY(QVariantList diagnostics READ diagnostics NOTIFY metricsChanged)
public:
    explicit SystemMonitor(QObject *parent = nullptr);
    ~SystemMonitor() override;

    int samplingInterval() const { return m_samplingInterval; }
    bool live() const { return m_status.startsWith(QStringLiteral("Connected")); }
    double collectorCpu() const { return m_collectorCpu; }
    double collectorMemoryMiB() const { return m_collectorMemoryMiB; }
    double historySeconds() const {
        return m_arrivals.size() < 2 ? 0.0 : (m_arrivals.last() - m_arrivals.first()) / 1000.0;
    }
    double collectionDurationMs() const { return m_collectionDurationMs; }
    QVariantList capabilities() const { return m_capabilities; }
    QString status() const { return m_status; }
    QString cpuUsage() const { return m_cpuUsage; }
    QString memoryUsage() const { return m_memoryUsage; }
    QString processCount() const { return m_processCount; }
    QString platform() const { return m_platform; }
    QString hostname() const { return m_hostname; }

    QVariantList cpuHistory() const { return m_cpuHistory; }
    QVariantList memoryHistory() const { return m_memoryHistory; }
    double cpuPercent() const { return m_cpuPercent; }
    double memoryPercent() const { return m_memoryPercent; }

    QVariantMap platformDetails() const { return m_platformDetails; }
    QVariantMap diskRateHistory() const { return m_diskRateHistory; }
    QVariantMap diskHistory() const { return m_diskHistory; }
    QVariantList blockDevices() const { return m_blockDevices; }
    QVariantList cpuFrequency() const { return m_cpuFrequency; }
    QVariantList hardwareMetrics() const { return m_hardwareMetrics; }
    QVariantList disks() const { return m_disks; }
    QVariantList networks() const { return m_networks; }
    QString cpuBrand() const { return m_cpuBrand; }
    QString kernel() const { return m_kernel; }
    QString uptime() const { return m_uptime; }
    QString swapUsage() const { return m_swapUsage; }
    int cpuCount() const { return m_cpuCount; }
    QVariantList processes() const { return m_processes; }
    QVariantList sensors() const { return m_sensors; }
    QVariantList coreUsage() const { return m_coreUsage; }
    QVariantList gpu() const { return m_gpu; }
    QVariantList usb() const { return m_usb; }
    QVariantList displays() const { return m_displays; }
    QVariantList cooling() const { return m_cooling; }
    QVariantList gamingActivity() const { return m_gamingActivity; }
    bool hasGamingActivity() const { return m_hasGamingActivity; }
    QVariantList gaming() const { return m_gaming; }
    QVariantList wireless() const { return m_wireless; }
    QVariantList diagnostics() const { return m_diagnostics; }
    Q_INVOKABLE void start(const QString &backendPath = QString());
    Q_INVOKABLE void stop();
    Q_INVOKABLE void reconnect();
    Q_INVOKABLE void setSamplingInterval(int milliseconds);

signals:
    void samplingIntervalChanged();
    void statusChanged();
    void metricsChanged();

private slots:
    void readBackendOutput();
    void handleBackendError(QProcess::ProcessError error);
    void handleBackendFinished(int exitCode, QProcess::ExitStatus exitStatus);

private:
    friend class SystemMonitorTest;
    void setStatus(const QString &status);
    void consumeLine(const QByteArray &line);
    void consumeBytes(const QByteArray &bytes);
    QString findBackend(const QString &requestedPath) const;

    QElapsedTimer m_clock;
    QList<qint64> m_arrivals;
    double m_collectorCpu = -1;
    double m_collectorMemoryMiB = -1;
    double m_collectionDurationMs = -1;
    QVariantList m_capabilities;
    QVariantList m_cpuHistory, m_memoryHistory;
    double m_cpuPercent = 0, m_memoryPercent = 0;
    QTimer m_watchdog;
    QTimer m_killTimeout;
    QTimer m_restart;
    bool m_restarting = false;
    int m_samplingInterval = 1000;
    QVariantList m_disks, m_networks;
    QVariantMap m_platformDetails, m_diskHistory, m_diskRateHistory;
    QVariantList m_blockDevices, m_cpuFrequency, m_hardwareMetrics;
    QString m_cpuBrand = QStringLiteral("—"), m_kernel = QStringLiteral("—"), m_uptime = QStringLiteral("—");
    QString m_swapUsage = QStringLiteral("—");
    int m_cpuCount = 0;
    QVariantList m_processes, m_sensors, m_coreUsage;
    QVariantList m_gpu, m_usb, m_displays, m_cooling, m_gaming;
    bool m_hasGamingActivity = false;
    QVariantList m_gamingActivity;
    QVariantList m_wireless, m_diagnostics;
    QProcess m_process;
    QByteArray m_buffer;
    bool m_discardOversizedLine = false;
    QString m_status = QStringLiteral("Backend not started");
    QString m_cpuUsage = QStringLiteral("—");
    QString m_memoryUsage = QStringLiteral("—");
    QString m_processCount = QStringLiteral("—");
    QString m_platform = QStringLiteral("Detecting…");
    QString m_hostname = QStringLiteral("—");
};
