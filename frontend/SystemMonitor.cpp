#include "SystemMonitor.h"

#include <QCoreApplication>
#include <QDir>
#include <QFileInfo>
#include <QJsonDocument>
#include <QJsonObject>
#include <QJsonArray>
#include <QtGlobal>

SystemMonitor::SystemMonitor(QObject *parent)
    : QObject(parent)
{
    m_clock.start();
    m_killTimeout.setSingleShot(true);
    connect(&m_killTimeout, &QTimer::timeout, &m_process, &QProcess::kill);
    m_restart.setSingleShot(true);
    connect(&m_restart, &QTimer::timeout, this, [this] {
        m_restarting = false;
        start(m_process.program());
    });
    m_watchdog.setSingleShot(true);
    connect(&m_watchdog, &QTimer::timeout, this, [this] {
        setStatus(QStringLiteral("Backend stalled — no recent metrics"));
    });
    connect(&m_process, &QProcess::readyReadStandardError, this, [this] {
        m_process.readAllStandardError();
    });
    connect(&m_process, &QProcess::readyReadStandardOutput,
            this, &SystemMonitor::readBackendOutput);
    connect(&m_process, &QProcess::errorOccurred,
            this, &SystemMonitor::handleBackendError);
    connect(&m_process, qOverload<int, QProcess::ExitStatus>(&QProcess::finished),
            this, &SystemMonitor::handleBackendFinished);
}

SystemMonitor::~SystemMonitor()
{
    stop();
}

QString SystemMonitor::findBackend(const QString &requestedPath) const
{
    const QString configuredPath = requestedPath.isEmpty()
        ? qEnvironmentVariable("MIZZY_MANAGER_BACKEND")
        : requestedPath;
    if (!configuredPath.isEmpty() && QFileInfo::exists(configuredPath))
        return QFileInfo(configuredPath).absoluteFilePath();

#ifdef Q_OS_WIN
    const QString executable = QStringLiteral("mizzy-manager-backend.exe");
#else
    const QString executable = QStringLiteral("mizzy-manager-backend");
#endif

    const QDir appDir(QCoreApplication::applicationDirPath());
    const QString besideUi = appDir.filePath(executable);
    if (QFileInfo::exists(besideUi))
        return besideUi;

    return {};
}

void SystemMonitor::start(const QString &backendPath)
{
    if (m_restarting || m_process.state() != QProcess::NotRunning)
        return;

    const QString executable = findBackend(backendPath);
    if (executable.isEmpty()) {
        setStatus(QStringLiteral("Backend not found — place it beside the UI or pass its path"));
        return;
    }

    m_buffer.clear();
    m_discardOversizedLine = false;
    m_cpuHistory.clear();
    m_memoryHistory.clear();
    m_arrivals.clear();
    m_collectorCpu = -1;
    m_collectorMemoryMiB = -1;
    m_collectionDurationMs = -1;
    m_capabilities.clear();
    m_platformDetails.clear();
    m_blockDevices.clear();
    m_diskHistory.clear();
    m_diskRateHistory.clear();
    m_cpuFrequency.clear();
    m_hardwareMetrics.clear();
    m_gamingActivity.clear();
    m_hasGamingActivity = false;
    emit metricsChanged();
    m_process.setProgram(executable);
    m_process.setArguments({QStringLiteral("--watch"),
                            QStringLiteral("--interval-ms"),
                            QString::number(m_samplingInterval)});
    m_process.setProcessChannelMode(QProcess::SeparateChannels);
    setStatus(QStringLiteral("Starting backend…"));
    m_process.start();
    m_watchdog.start(qMax(5000, m_samplingInterval * 3));
}

void SystemMonitor::setSamplingInterval(int milliseconds)
{
    const int interval = qBound(500, milliseconds, 3000);
    if (m_samplingInterval == interval)
        return;
    m_samplingInterval = interval;
    emit samplingIntervalChanged();
    if (m_process.state() != QProcess::NotRunning)
        reconnect();
}

void SystemMonitor::reconnect()
{
    if (m_restarting)
        return;
    if (m_process.state() == QProcess::NotRunning) {
        start(m_process.program());
        return;
    }

    // Collapse further interval changes until the previous collector exits.
    m_restarting = true;
    m_watchdog.stop();
    setStatus(QStringLiteral("Restarting backend…"));
    m_killTimeout.start(1500);
    m_process.terminate();
}

void SystemMonitor::stop()
{
    m_restarting = false;
    m_killTimeout.stop();
    m_restart.stop();
    m_watchdog.stop();
    if (m_process.state() == QProcess::NotRunning) {
        setStatus(QStringLiteral("Backend stopped"));
        return;
    }

    m_process.terminate();
    if (!m_process.waitForFinished(1500)) {
        m_process.kill();
        m_process.waitForFinished(1000);
    }
}

void SystemMonitor::setStatus(const QString &status)
{
    if (m_status == status)
        return;
    m_status = status;
    emit statusChanged();
}

void SystemMonitor::readBackendOutput()
{
    const auto bytes = m_process.readAllStandardOutput();
    if (!m_restarting)
        consumeBytes(bytes);
}

void SystemMonitor::consumeBytes(const QByteArray &bytes)
{
    constexpr qsizetype limit = 1024 * 1024;
    qsizetype offset = 0;
    while (offset < bytes.size()) {
        const qsizetype newline = bytes.indexOf('\n', offset);
        const qsizetype end = newline < 0 ? bytes.size() : newline;
        const qsizetype length = end - offset;
        if (!m_discardOversizedLine) {
            if (length > limit - m_buffer.size()) {
                m_buffer.clear();
                m_discardOversizedLine = true;
                setStatus(QStringLiteral("Backend protocol error: oversized JSON line"));
            } else {
                m_buffer.append(bytes.constData() + offset, length);
            }
        }
        if (newline < 0)
            break;
        if (!m_discardOversizedLine) {
            const QByteArray line = m_buffer.trimmed();
            if (!line.isEmpty())
                consumeLine(line);
        }
        m_buffer.clear();
        m_discardOversizedLine = false;
        offset = newline + 1;
    }
}

void SystemMonitor::consumeLine(const QByteArray &line)
{
    if (line.size() > 1024 * 1024) {
        setStatus(QStringLiteral("Backend protocol error: oversized JSON line"));
        return;
    }
    QJsonParseError parseError{};
    const QJsonDocument document = QJsonDocument::fromJson(line, &parseError);
    if (parseError.error != QJsonParseError::NoError || !document.isObject()) {
        setStatus(QStringLiteral("Backend protocol error: invalid JSON"));
        return;
    }

    const QJsonObject data = document.object();
    if (data.value(QStringLiteral("schema_version")).toInt(-1) != 1) {
        setStatus(QStringLiteral("Backend protocol error: unsupported schema"));
        return;
    }

    const double cpu = data.value(QStringLiteral("cpu_usage_percent")).toDouble(-1.0);
    const double memoryTotal = data.value(QStringLiteral("memory_total_bytes")).toDouble(0.0);
    const double memoryUsed = data.value(QStringLiteral("memory_used_bytes")).toDouble(-1.0);
    const int processes = data.value(QStringLiteral("process_count")).toInt(-1);

    if (!qIsFinite(cpu) || cpu < 0.0 || cpu > 100.0 ||
        !qIsFinite(memoryTotal) || !qIsFinite(memoryUsed) ||
        memoryTotal <= 0.0 || memoryUsed < 0.0 || memoryUsed > memoryTotal ||
        processes < 0) {
        setStatus(QStringLiteral("Backend protocol error: metric out of range"));
        return;
    }

    const double ownCpu = data.value(QStringLiteral("collector_cpu_percent")).toDouble(-1);
    const double ownBytes = data.value(QStringLiteral("collector_memory_bytes")).toDouble(-1);
    m_collectorCpu = qIsFinite(ownCpu) && ownCpu >= 0 ? ownCpu : -1;
    m_collectorMemoryMiB = qIsFinite(ownBytes) && ownBytes >= 0 ? ownBytes / 1048576.0 : -1;
    const double duration = data.value(QStringLiteral("collection_duration_ms")).toDouble(-1);
    m_collectionDurationMs = qIsFinite(duration) && duration >= 0 ? duration : -1;
    m_capabilities = data.value(QStringLiteral("capabilities")).toArray().toVariantList();
    m_platformDetails = data.value(QStringLiteral("platform")).toObject().toVariantMap();
    m_blockDevices = data.value(QStringLiteral("block_devices")).toArray().toVariantList();
    QVariantMap nextHistory, nextRateHistory;
    for (const auto &device : m_blockDevices) {
        const auto disk = device.toMap();
        const auto name = disk.value(QStringLiteral("name")).toString();
        if (name.isEmpty() || nextHistory.contains(name))
            continue;
        auto samples = m_diskHistory.value(name).toList();
        const auto busy = disk.value(QStringLiteral("busy_percent"));
        bool ok = false;
        const double value = busy.toDouble(&ok);
        samples.append(ok && !busy.isNull() && qIsFinite(value) && value >= 0 && value <= 100
                           ? QVariant(value) : QVariant());
        while (samples.size() > 60)
            samples.removeFirst();
        nextHistory.insert(name, samples);
        auto rates = m_diskRateHistory.value(name).toMap();
        for (const auto &key : {QStringLiteral("read_bytes_per_second"),
                                QStringLiteral("write_bytes_per_second")}) {
            auto history = rates.value(key).toList();
            const auto rate = disk.value(key);
            bool valid = false;
            const double number = rate.toDouble(&valid);
            history.append(valid && !rate.isNull() && qIsFinite(number) && number >= 0
                               ? QVariant(number) : QVariant());
            while (history.size() > 60)
                history.removeFirst();
            rates.insert(key, history);
        }
        nextRateHistory.insert(name, rates);
    }
    m_diskHistory = nextHistory;
    m_diskRateHistory = nextRateHistory;
    m_cpuFrequency = data.value(QStringLiteral("cpu_frequency_mhz")).toArray().toVariantList();
    m_hardwareMetrics = data.value(QStringLiteral("hardware_metrics")).toArray().toVariantList();
    m_disks = data.value(QStringLiteral("disks")).toArray().toVariantList();
    m_networks = data.value(QStringLiteral("networks")).toArray().toVariantList();
    m_cpuBrand = data.value(QStringLiteral("cpu_brand")).toString(QStringLiteral("Unknown"));
    m_kernel = data.value(QStringLiteral("kernel_version")).toString(QStringLiteral("Unknown"));
    const auto seconds = data.value(QStringLiteral("uptime_seconds")).toInteger(-1);
    m_uptime = seconds < 0 ? QStringLiteral("—") : QStringLiteral("%1d %2h %3m").arg(seconds / 86400).arg(seconds / 3600 % 24).arg(seconds / 60 % 60);
    m_cpuCount = data.value(QStringLiteral("cpu_count")).toInt();
    const auto swapTotal = data.value(QStringLiteral("swap_total_bytes")).toDouble(-1);
    const auto swapUsed = data.value(QStringLiteral("swap_used_bytes")).toDouble(-1);
    m_swapUsage = !qIsFinite(swapTotal) || !qIsFinite(swapUsed) || swapTotal < 0 || swapUsed < 0 || swapUsed > swapTotal ? QStringLiteral("—") : QStringLiteral("%1 / %2 GiB").arg(swapUsed / 1073741824.0, 0, 'f', 2).arg(swapTotal / 1073741824.0, 0, 'f', 2);
    m_processes = data.value(QStringLiteral("processes")).toArray().toVariantList();
    m_sensors = data.value(QStringLiteral("sensors")).toArray().toVariantList();
    m_coreUsage = data.value(QStringLiteral("core_usage")).toArray().toVariantList();
    m_gpu = data.value(QStringLiteral("gpu")).toArray().toVariantList();
    m_usb = data.value(QStringLiteral("usb")).toArray().toVariantList();
    m_displays = data.value(QStringLiteral("displays")).toArray().toVariantList();
    m_cooling = data.value(QStringLiteral("cooling")).toArray().toVariantList();
    const auto activity = data.value(QStringLiteral("gaming_activity"));
    m_hasGamingActivity = activity.isArray();
    m_gamingActivity.clear();
    for (const auto &entry : activity.toArray()) {
        const auto row = entry.toObject();
        const auto category = row.value(QStringLiteral("category")).toString();
        if ((category != QStringLiteral("Game") && category != QStringLiteral("Launcher") &&
             category != QStringLiteral("Tool")) ||
            row.value(QStringLiteral("title")).toString().trimmed().isEmpty() ||
            row.value(QStringLiteral("instances")).toInt() < 1 ||
            row.value(QStringLiteral("cpu_percent")).toDouble(-1) < 0 ||
            row.value(QStringLiteral("memory_bytes")).toDouble(-1) < 0 ||
            row.value(QStringLiteral("longest_runtime_seconds")).toDouble(-1) < 0)
            continue;
        m_gamingActivity.append(row.toVariantMap());
    }
    m_gaming = data.value(QStringLiteral("gaming")).toArray().toVariantList();
    m_wireless = data.value(QStringLiteral("wireless")).toArray().toVariantList();
    m_diagnostics = data.value(QStringLiteral("diagnostics")).toArray().toVariantList();
    m_cpuPercent = cpu;
    m_memoryPercent = 100.0 * memoryUsed / memoryTotal;
    m_arrivals.append(m_clock.elapsed());
    m_cpuHistory.append(m_cpuPercent);
    m_memoryHistory.append(m_memoryPercent);
    if (m_arrivals.size() > 60) {
        m_arrivals.removeFirst();
        m_cpuHistory.removeFirst();
        m_memoryHistory.removeFirst();
    }
    m_watchdog.start(qMax(5000, m_samplingInterval * 3));
    m_cpuUsage = QString::number(cpu, 'f', 1) + QStringLiteral("%");
    const double usedGiB = memoryUsed / (1024.0 * 1024.0 * 1024.0);
    const double totalGiB = memoryTotal / (1024.0 * 1024.0 * 1024.0);
    m_memoryUsage = QStringLiteral("%1 / %2 GiB")
                        .arg(usedGiB, 0, 'f', 2)
                        .arg(totalGiB, 0, 'f', 2);
    m_processCount = QString::number(processes);
    m_hostname = data.value(QStringLiteral("hostname")).toString(QStringLiteral("Unknown"));

    const QString os = data.value(QStringLiteral("os_name")).toString(QStringLiteral("Unknown"));
    const QString version = data.value(QStringLiteral("os_version")).toString();
    m_platform = version.isEmpty() ? os : os + QStringLiteral(" ") + version;

    setStatus(QStringLiteral("Connected · live metrics"));
    emit metricsChanged();
}

void SystemMonitor::handleBackendError(QProcess::ProcessError error)
{
    if (error == QProcess::FailedToStart) {
        m_watchdog.stop();
        m_killTimeout.stop();
        m_restarting = false;
    } else if (m_restarting) {
        return;
    }
    setStatus(QStringLiteral("Backend process error: ") + m_process.errorString());
}

void SystemMonitor::handleBackendFinished(int exitCode, QProcess::ExitStatus exitStatus)
{
    m_watchdog.stop();
    m_killTimeout.stop();
    if (m_restarting) {
        // Leave the finished signal before reusing this QProcess.
        m_restart.start(0);
        return;
    }
    if (exitStatus == QProcess::CrashExit || exitCode != 0)
        setStatus(QStringLiteral("Backend exited unexpectedly (%1)").arg(exitCode));
    else
        setStatus(QStringLiteral("Backend stopped"));
}
