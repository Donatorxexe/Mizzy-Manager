import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtCore

ApplicationWindow {
    id: window
    width: 1240
    height: 800
    minimumWidth: 900
    minimumHeight: 640
    visible: true
    title: "Mizzy Manager"
    color: "#11111b"

    readonly property string historyLabel: !systemMonitor.live ? "Offline" :
        systemMonitor.cpuHistory.length + "/60 samples · " + systemMonitor.historySeconds.toFixed(1) + " s"
    property string activePage: "Overview"
    property string navigationFilter: ""
    property string inventoryFilter: ""
    property bool compactNavigation: width < 1050 || preferences.compactSidebar
    property bool showOverviewCharts: preferences.showCharts
    readonly property var intervals: [500, 1000, 2000, 3000]
    readonly property var accents: ["Lavender", "Blue", "Green", "Peach"]

    function applyInterval(value) {
        preferences.samplingInterval = intervals.indexOf(value) >= 0 ? value : 1000
        systemMonitor.setSamplingInterval(preferences.samplingInterval)
    }

    function restoreWindowSize() {
        width = Math.max(minimumWidth, Math.min(preferences.savedWidth, Screen.desktopAvailableWidth))
        height = Math.max(minimumHeight, Math.min(preferences.savedHeight, Screen.desktopAvailableHeight))
    }

    function restoreDefaults() {
        preferences.showCharts = true
        preferences.compactSidebar = false
        preferences.accentChoice = accents[0]
        preferences.rememberWindowSize = true
        preferences.savedWidth = 1240
        preferences.savedHeight = 800
        if (visibility === Window.Windowed)
            restoreWindowSize()
        applyInterval(1000)
    }

    Settings {
        id: preferences
        category: "Interface"
        property bool showCharts: true
        property bool compactSidebar: false
        property string accentChoice: "Lavender"
        property int samplingInterval: 1000
        property bool rememberWindowSize: true
        property int savedWidth: 1240
        property int savedHeight: 800
    }
    onActivePageChanged: inventoryFilter = ""
    property color textPrimary: "#cdd6f4"
    property color textMuted: "#9399b2"
    property color surface: "#181825"
    property color surfaceRaised: "#1e1e2e"
    property color border: "#313244"
    property color accent: preferences.accentChoice === "Blue" ? "#89b4fa" : preferences.accentChoice === "Green" ? "#a6e3a1" : preferences.accentChoice === "Peach" ? "#fab387" : "#cba6f7"
    property color green: "#a6e3a1"
    property color blue: "#89b4fa"
    property color peach: "#fab387"

    readonly property var activityRows: activePage === "Gaming" && systemMonitor.live && systemMonitor.hasGamingActivity
        ? systemMonitor.gamingActivity.map(activityRow) : []

    function activityRow(entry) {
        const seconds = Math.floor(entry.longest_runtime_seconds)
        const hours = Math.floor(seconds / 3600)
        const minutes = Math.floor(seconds / 60) % 60
        const elapsed = hours + "h " + minutes + "m " + (seconds % 60) + "s"
        return {
            category: entry.category,
            name: entry.title,
            title: entry.category + " · " + entry.title + (entry.instances > 1 ? " × " + entry.instances : ""),
            detail: "CPU " + entry.cpu_percent.toFixed(1) + "% · RAM " +
                    (entry.memory_bytes / 1048576).toFixed(1) + " MiB · " + elapsed
        }
    }

    function gamingRows(scope) {
        if (!systemMonitor.live) return []
        if (scope >= 1 && scope <= 3)
            return activityRows.filter(row => row.category === ["", "Game", "Launcher", "Tool"][scope])
        const tools = systemMonitor.gaming.map(tool => ({title: "PATH · " + tool.title, detail: tool.detail}))
        return scope === 4 ? tools : activityRows.concat(tools)
    }

    function rateText(value) {
        return typeof value === "number" && isFinite(value) && value >= 0
            ? (value / 1048576).toFixed(2) + " MiB/s" : "Unavailable"
    }

    Shortcut { sequence: "Ctrl+1"; onActivated: window.activePage = "Overview" }
    Shortcut { sequence: "Ctrl+2"; onActivated: window.activePage = "Performance" }
    Shortcut { sequence: "Ctrl+3"; onActivated: window.activePage = "Processes" }
    Shortcut { sequence: "Ctrl+4"; onActivated: window.activePage = "Disk activity" }
    Shortcut { sequence: "Ctrl+5"; onActivated: window.activePage = "Gaming" }
    Shortcut { sequence: "Ctrl+F"; onActivated: navigationSearch.forceActiveFocus() }

    onClosing: {
        if (preferences.rememberWindowSize && visibility === Window.Windowed) {
            preferences.savedWidth = width
            preferences.savedHeight = height
        }
    }
    Component.onDestruction: systemMonitor.stop()

    Rectangle {
        anchors.fill: parent
        color: window.color

        RowLayout {
            anchors.fill: parent
            spacing: 0

            // Navigation rail
            Rectangle {
                Layout.preferredWidth: window.compactNavigation ? 184 : 238
                Layout.fillHeight: true
                color: "#181825"

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: window.compactNavigation ? 12 : 22
                    spacing: 8

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 12
                        Rectangle {
                            width: 42; height: 42; radius: 13
                            color: "#302747"
                            border.color: "#51406d"
                            Label {
                                anchors.centerIn: parent
                                text: "M"
                                color: window.accent
                                font.pixelSize: 25
                                font.bold: true
                            }
                        }
                        ColumnLayout {
                            spacing: 1
                            Label { text: "MIZZY"; color: window.textPrimary; font.pixelSize: 18; font.bold: true; }
                            Label { text: "MANAGER"; color: window.textMuted; font.pixelSize: 10; font.letterSpacing: 2.2 }
                        }
                    }

                    Item { Layout.preferredHeight: 28 }
                    Label {
                        text: "WORKSPACE"
                        color: "#6c7086"
                        font.pixelSize: 10
                        font.bold: true
                        font.letterSpacing: 1.5
                        leftPadding: 10
                    }

                    TextField {
                        Layout.fillWidth: true
                        id: navigationSearch
                        placeholderText: "Find a page… (Ctrl+F)"
                        color: window.textPrimary
                        onTextChanged: window.navigationFilter = text.toLowerCase()
                        background: Rectangle { radius: 8; color: window.surfaceRaised; border.color: window.border }
                    }

                    ScrollView {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        clip: true
                        contentWidth: availableWidth
                        ColumnLayout {
                            width: parent.width
                    Repeater {
                        model: [
                            { name: "Overview", glyph: "◫", section: "SYSTEM" },
                            { name: "Performance", glyph: "⌁" },
                            { name: "Hardware", glyph: "▦" },
                            { name: "Storage", glyph: "▤", section: "RESOURCES" },
                            { name: "Disk activity", glyph: "⌁" },
                            { name: "Network", glyph: "⌘" },
                            { name: "Processes", glyph: "≋" },
                            { name: "Sensors", glyph: "◉", section: "DEVICES" },
                            { name: "Live metrics", glyph: "⌁" },
                            { name: "CPU cores", glyph: "▦" },
                            { name: "GPU", glyph: "▣" },
                            { name: "Cooling", glyph: "◉" },
                            { name: "USB", glyph: "↔" },
                            { name: "Displays", glyph: "▭" },
                            { name: "Gaming", glyph: "◇", section: "TOOLS" },
                            { name: "Wireless", glyph: "⌁" },
                            { name: "Diagnostics", glyph: "⊙" },
                            { name: "Settings", glyph: "⚙" }
                        ]
                        delegate: ColumnLayout {
                            required property var modelData
                            Layout.fillWidth: true
                            visible: modelData.name.toLowerCase().includes(window.navigationFilter)
                            spacing: 3
                            Label {
                                visible: !!modelData.section && !window.navigationFilter.length
                                text: modelData.section || ""
                                color: window.textMuted
                                font.pixelSize: 9
                                font.letterSpacing: 1.2
                                Layout.topMargin: 8
                                Layout.leftMargin: 10
                            }
                            Button {
                            Layout.fillWidth: true
                            Layout.preferredHeight: 40
                            flat: true
                            Accessible.name: modelData.name
                            onClicked: window.activePage = modelData.name
                            background: Rectangle {
                                radius: 10
                                color: window.activePage === modelData.name ? "#302747" : (parent.hovered ? "#242436" : "transparent")
                                border.color: window.activePage === modelData.name ? "#51406d" : "transparent"
                            }
                            contentItem: RowLayout {
                                spacing: 13
                                Label {
                                    text: modelData.glyph
                                    color: window.activePage === modelData.name ? window.accent : "#7f849c"
                                    font.pixelSize: 19
                                    Layout.leftMargin: 5
                                }
                                Label {
                                    text: modelData.name
                                    color: window.activePage === modelData.name ? window.textPrimary : "#a6adc8"
                                    font.pixelSize: 13
                                    font.weight: window.activePage === modelData.name ? Font.DemiBold : Font.Normal
                                    Layout.fillWidth: true
                                }
                                Rectangle {
                                    visible: window.activePage === modelData.name
                                    width: 5; height: 5; radius: 3
                                    color: window.accent
                                }
                            }
                        }
                        }
                    }

                        }
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        radius: 12
                        color: "#202031"
                        border.color: window.border
                        implicitHeight: 78
                        ColumnLayout {
                            anchors.fill: parent
                            anchors.margins: 13
                            spacing: 5
                            Label { text: "EVOLUTION 2.0"; color: window.textPrimary; font.pixelSize: 11; font.bold: true; }
                            Label { text: "Early development build"; color: window.textMuted; font.pixelSize: 10; }
                            Label { text: "Rust  •  Qt Quick"; color: window.accent; font.pixelSize: 10; }
                        }
                    }
                }
            }

            // Main workspace
            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.margins: window.compactNavigation ? 12 : 20
                spacing: 12

                RowLayout {
                    Layout.fillWidth: true
                    ColumnLayout {
                        spacing: 4
                        Label {
                            text: "EVOLUTION / WORKSPACE"
                            color: window.textMuted
                            font.pixelSize: 10
                            font.bold: true
                            font.letterSpacing: 2
                        }
                        Label {
                            text: window.activePage === "Overview" ? "System overview" : window.activePage
                            color: window.textPrimary
                            font.pixelSize: 29
                            font.weight: Font.DemiBold
                        }
                    }
                    Item { Layout.fillWidth: true }
                    Button {
                        text: "Reconnect"
                        visible: !systemMonitor.live && window.activePage !== "Overview"
                        onClicked: systemMonitor.reconnect()
                    }
                    Rectangle {
                        radius: 18
                        color: "#202031"
                        border.color: window.border
                        implicitWidth: 150
                        implicitHeight: 36
                        RowLayout {
                            anchors.centerIn: parent
                            spacing: 8
                            Rectangle {
                                width: 7; height: 7; radius: 4
                                color: systemMonitor.live ? window.green : window.peach
                            }
                            Label {
                                text: systemMonitor.live ? "LIVE SYSTEM" : "NOT LIVE"
                                color: window.textMuted
                                font.pixelSize: 10
                                font.bold: true
                                font.letterSpacing: 1
                            }
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    radius: 16
                    color: "#211d30"
                    border.color: "#403451"
                    visible: window.activePage === "Overview"
                    implicitHeight: window.height < 760 ? 64 : 82
                    RowLayout {
                        anchors.fill: parent
                        anchors.margins: 22
                        spacing: 18
                        Rectangle {
                            width: 48; height: 48; radius: 14
                            color: "#352a4b"
                            Label { anchors.centerIn: parent; text: "✦"; color: window.accent; font.pixelSize: 23 }
                        }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 5
                            Label { text: "Your machine, at a glance."; color: window.textPrimary; font.pixelSize: 16; font.bold: true }
                            Label {
                                text: systemMonitor.hostname === "—" ? "Waiting for the system collector…" : systemMonitor.hostname + "  ·  " + systemMonitor.platform
                                color: window.textMuted
                                font.pixelSize: 11
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                        }
                        Button {
                            text: "Reconnect"
                            flat: true
                            onClicked: systemMonitor.reconnect()
                            contentItem: Label { text: parent.text; color: window.accent; font.pixelSize: 12; font.bold: true; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
                            background: Rectangle { radius: 9; color: "#352a4b"; border.color: "#51406d" }
                        }
                    }
                }

                Label {
                    visible: window.activePage === "Overview"
                    text: "LIVE METRICS"
                    color: window.textMuted
                    font.pixelSize: 10
                    font.bold: true
                    font.letterSpacing: 1.6
                }

                GridLayout {
                    visible: window.activePage === "Overview"
                    Layout.fillWidth: true
                    columns: 2
                    columnSpacing: 12
                    rowSpacing: 10

                    // CPU card
                    Rectangle {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 130
                        radius: 14
                        color: window.surfaceRaised
                        border.color: window.border
                        ColumnLayout {
                            anchors.fill: parent
                            anchors.margins: 19
                            spacing: 10
                            RowLayout {
                                Layout.fillWidth: true
                                Label { text: "CPU LOAD"; color: window.textMuted; font.pixelSize: 10; font.bold: true; font.letterSpacing: 1.2 }
                                Item { Layout.fillWidth: true }
                                Label { text: "◉"; color: window.blue; font.pixelSize: 16 }
                            }
                            Label { text: systemMonitor.live ? systemMonitor.cpuUsage : "—"; color: window.textPrimary; font.pixelSize: 31; font.bold: true }
                            Rectangle {
                                Layout.fillWidth: true; height: 7; radius: 4; color: "#313244"
                                Rectangle {
                                    width: parent.width * Math.max(0, Math.min(1, systemMonitor.cpuPercent / 100))
                                    height: parent.height; radius: 4; color: window.blue
                                }
                            }
                            Label { text: systemMonitor.cpuCount + " logical processors"; color: window.textMuted; font.pixelSize: 10 }
                        }
                    }

                    // Memory card
                    Rectangle {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 130
                        radius: 14
                        color: window.surfaceRaised
                        border.color: window.border
                        ColumnLayout {
                            anchors.fill: parent
                            anchors.margins: 19
                            spacing: 10
                            RowLayout {
                                Layout.fillWidth: true
                                Label { text: "MEMORY"; color: window.textMuted; font.pixelSize: 10; font.bold: true; font.letterSpacing: 1.2 }
                                Item { Layout.fillWidth: true }
                                Label { text: "▥"; color: window.accent; font.pixelSize: 16 }
                            }
                            Label { text: systemMonitor.live ? systemMonitor.memoryUsage : "—"; color: window.textPrimary; font.pixelSize: 25; font.bold: true }
                            Rectangle {
                                Layout.fillWidth: true; height: 7; radius: 4; color: "#313244"
                                Rectangle {
                                    width: parent.width * Math.max(0, Math.min(1, systemMonitor.memoryPercent / 100))
                                    height: parent.height; radius: 4; color: window.accent
                                }
                            }
                            Label { text: "Swap: " + systemMonitor.swapUsage; color: window.textMuted; font.pixelSize: 10 }
                        }
                    }

                    // Processes card
                    Rectangle {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 100
                        radius: 14
                        color: window.surfaceRaised
                        border.color: window.border
                        RowLayout {
                            anchors.fill: parent
                            anchors.margins: 19
                            spacing: 15
                            Rectangle {
                                width: 42; height: 42; radius: 12; color: "#24352e"
                                Label { anchors.centerIn: parent; text: "≋"; color: window.green; font.pixelSize: 22 }
                            }
                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 5
                                Label { text: "RUNNING PROCESSES"; color: window.textMuted; font.pixelSize: 10; font.bold: true; font.letterSpacing: 1 }
                                Label { text: systemMonitor.live ? systemMonitor.processCount : "—"; color: window.textPrimary; font.pixelSize: 26; font.bold: true }
                            }
                        }
                    }

                    // Platform card
                    Rectangle {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 100
                        radius: 14
                        color: window.surfaceRaised
                        border.color: window.border
                        RowLayout {
                            anchors.fill: parent
                            anchors.margins: 19
                            spacing: 15
                            Rectangle {
                                width: 42; height: 42; radius: 12; color: "#3a3028"
                                Label { anchors.centerIn: parent; text: "⌘"; color: window.peach; font.pixelSize: 20 }
                            }
                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 5
                                Label { text: "OPERATING SYSTEM"; color: window.textMuted; font.pixelSize: 10; font.bold: true; font.letterSpacing: 1 }
                                Label {
                                    text: systemMonitor.platform
                                    color: window.textPrimary
                                    font.pixelSize: 15
                                    font.bold: true
                                    elide: Text.ElideRight
                                    Layout.fillWidth: true
                                }
                            }
                        }
                    }
                }

                GridLayout {
                    visible: window.activePage === "Overview"
                    Layout.fillWidth: true
                    columns: 2
                    columnSpacing: 12
                    Repeater {
                        model: [
                            { title: "UPTIME", value: systemMonitor.uptime, tint: window.green },
                            { title: "COLLECTION LATENCY", value: systemMonitor.collectionDurationMs < 0 ? "—" : systemMonitor.collectionDurationMs.toFixed(1) + " ms", tint: window.blue },
                            { title: "MOUNTED VOLUMES", value: String(systemMonitor.disks.length), tint: window.peach },
                            { title: "NETWORK INTERFACES", value: String(systemMonitor.networks.length), tint: window.blue }
                        ]
                        delegate: Rectangle {
                            required property var modelData
                            Layout.fillWidth: true
                            Layout.preferredHeight: 72
                            radius: 12
                            color: window.surfaceRaised
                            border.color: window.border
                            ColumnLayout {
                                anchors.fill: parent
                                anchors.margins: 10
                                Label { text: modelData.title; color: window.textMuted; font.pixelSize: 9; font.bold: true }
                                Label { text: modelData.value; color: modelData.tint; font.pixelSize: 17; font.bold: true }
                            }
                        }
                    }
                }
                GridLayout {
                    visible: window.activePage === "Overview" && window.height >= 760 && window.showOverviewCharts
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    columns: 2
                    columnSpacing: 12
                    Repeater {
                        model: [
                            { title: "CPU HISTORY", samples: systemMonitor.cpuHistory, tint: window.blue },
                            { title: "RAM HISTORY", samples: systemMonitor.memoryHistory, tint: window.accent }
                        ]
                        delegate: Rectangle {
                            required property var modelData
                            Layout.fillWidth: true
                            Layout.fillHeight: true
                            Layout.minimumHeight: 75
                            radius: 12
                            color: window.surfaceRaised
                            border.color: window.border
                            ColumnLayout {
                                anchors.fill: parent
                                anchors.margins: 10
                                RowLayout {
                                    Layout.fillWidth: true
                                    Label { text: modelData.title; color: window.textMuted; font.pixelSize: 10; font.bold: true }
                                    Item { Layout.fillWidth: true }
                                    Label { text: window.historyLabel; color: window.textMuted; font.pixelSize: 9 }
                                }
                                Canvas {
                                    Layout.fillWidth: true
                                    Layout.fillHeight: true
                                    property var samples: modelData.samples
                                    property color tint: modelData.tint
                                    onSamplesChanged: requestPaint()
                                    onWidthChanged: requestPaint()
                                    onHeightChanged: requestPaint()
                                    onPaint: {
                                        const ctx = getContext("2d")
                                        ctx.clearRect(0, 0, width, height)
                                        ctx.strokeStyle = window.border
                                        for (let j = 0; j < 3; ++j) {
                                            const y = 2 + (height - 4) * j / 2
                                            ctx.beginPath()
                                            ctx.moveTo(0, y)
                                            ctx.lineTo(width, y)
                                            ctx.stroke()
                                        }
                                        ctx.strokeStyle = tint
                                        ctx.lineWidth = 2
                                        ctx.beginPath()
                                        let connected = false
                                        for (let i = 0; i < samples.length; ++i) {
                                            const value = samples[i]
                                            if (typeof value !== "number" || !isFinite(value)) {
                                                connected = false
                                                continue
                                            }
                                            const x = width * (60 - samples.length + i) / 59
                                            const y = 2 + (height - 4) * (1 - Math.max(0, Math.min(100, value)) / 100)
                                            if (connected) ctx.lineTo(x, y)
                                            else ctx.moveTo(x, y)
                                            connected = true
                                        }
                                        ctx.stroke()
                                    }
                                }
                            }
                            TapHandler { onTapped: window.activePage = "Performance" }
                        }
                    }
                }

                ColumnLayout {
                    visible: window.activePage === "Performance"
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 12
                    Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        text: window.historyLabel + " · Target " + systemMonitor.samplingInterval + " ms"
                        color: window.textMuted
                    }
                    Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        color: window.textPrimary
                        text: {
                            if (!systemMonitor.live) return "Collector unavailable"
                            const cpu = systemMonitor.collectorCpu
                            const ram = systemMonitor.collectorMemoryMiB
                            const duration = systemMonitor.collectionDurationMs
                            return "Collector   CPU " + (cpu >= 0 ? cpu.toFixed(1) + "%" : "—") +
                                "   ·   RAM " + (ram >= 0 ? ram.toFixed(1) + " MiB" : "—") +
                                "   ·   Collection " + (duration >= 0 ? duration.toFixed(1) + " ms" : "—")
                        }
                    }
                    Repeater {
                        model: [
                            { title: "CPU", tint: window.blue, samples: systemMonitor.cpuHistory, value: systemMonitor.cpuPercent },
                            { title: "Memory", tint: window.accent, samples: systemMonitor.memoryHistory, value: systemMonitor.memoryPercent }
                        ]
                        delegate: Rectangle {
                            required property var modelData
                            Layout.fillWidth: true
                            Layout.fillHeight: true
                            radius: 14
                            color: window.surfaceRaised
                            border.color: window.border
                            ColumnLayout {
                                anchors.fill: parent
                                anchors.margins: 16
                                RowLayout {
                                    Layout.fillWidth: true
                                    Label { text: modelData.title; color: window.textPrimary; font.bold: true }
                                    Item { Layout.fillWidth: true }
                                    Label { text: modelData.samples.length ? modelData.value.toFixed(1) + "%" : "—"; color: modelData.tint }
                                }
                                Canvas {
                                    id: plot
                                    Layout.fillWidth: true
                                    Layout.fillHeight: true
                                    property var samples: modelData.samples
                                    property color tint: modelData.tint
                                    onSamplesChanged: requestPaint()
                                    onWidthChanged: requestPaint()
                                    onHeightChanged: requestPaint()
                                    onPaint: {
                                        const ctx = getContext("2d")
                                        ctx.clearRect(0, 0, width, height)
                                        ctx.strokeStyle = "#313244"
                                        ctx.lineWidth = 1
                                        for (let j = 0; j <= 4; ++j) {
                                            const y = 4 + (height - 8) * j / 4
                                            ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(width, y); ctx.stroke()
                                        }
                                        if (!samples || samples.length < 2) return
                                        ctx.strokeStyle = tint
                                        ctx.lineWidth = 2
                                        ctx.beginPath()
                                        for (let i = 0; i < samples.length; ++i) {
                                            const x = width * (60 - samples.length + i) / 59
                                            const y = 4 + (height - 8) * (1 - samples[i] / 100)
                                            if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y)
                                        }
                                        ctx.stroke()
                                    }
                                }
                            }
                        }
                    }
                }

                ColumnLayout {
                    visible: window.activePage === "Processes"
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    TextField {
                        id: processSearch
                        Layout.fillWidth: true
                        placeholderText: "Search name or PID"
                        color: window.textPrimary
                        background: Rectangle { radius: 8; color: window.surfaceRaised; border.color: window.border }
                    }
                    ComboBox {
                        id: processSort
                        model: ["Memory", "CPU", "Read + write", "PID"]
                        Layout.fillWidth: true
                    }
                    Label { text: processList.count + " shown · up to 300 CPU, memory and I/O leaders · read-only"; color: window.textMuted }
                    RowLayout {
                        Layout.fillWidth: true
                        Layout.leftMargin: 8
                        Layout.rightMargin: 8
                        Label { text: "PID"; color: window.textMuted; Layout.preferredWidth: 65; font.bold: true }
                        Label { text: "PROCESS"; color: window.textMuted; Layout.fillWidth: true; font.bold: true }
                        Label { text: "CPU"; color: window.blue; Layout.preferredWidth: 80; font.bold: true }
                        Label { text: "RAM"; color: window.accent; Layout.preferredWidth: 100; font.bold: true }
                    }
                    ListView {
                        id: processList
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        clip: true
                        spacing: 4
                        model: window.activePage !== "Processes" ? [] : systemMonitor.processes.filter(p => (p.name + " " + p.pid).toLowerCase().includes(processSearch.text.toLowerCase())).sort((a,b) => {
                            if (processSort.currentIndex === 1) return b.cpu_percent - a.cpu_percent || a.pid - b.pid
                            if (processSort.currentIndex === 2) return ((b.read_bytes_delta || 0) + (b.written_bytes_delta || 0)) - ((a.read_bytes_delta || 0) + (a.written_bytes_delta || 0)) || a.pid - b.pid
                            if (processSort.currentIndex === 3) return a.pid - b.pid
                            return b.memory_bytes - a.memory_bytes || a.pid - b.pid
                        })
                        ScrollBar.vertical: ScrollBar {}
                        Label {
                            anchors.centerIn: parent
                            visible: processList.count === 0
                            text: systemMonitor.live ? "No matching processes" : "Collector unavailable"
                            color: window.textMuted
                        }
                        delegate: Rectangle {
                            required property var modelData
                            width: processList.width
                            height: 78
                            radius: 6
                            color: window.surfaceRaised
                            RowLayout {
                                anchors.fill: parent
                                anchors.margins: 8
                                Label { text: String(modelData.pid); color: window.textMuted; Layout.preferredWidth: 65 }
                                ColumnLayout {
                                    Layout.fillWidth: true
                                    Label { text: modelData.name; color: window.textPrimary; Layout.fillWidth: true; elide: Text.ElideRight }
                                    Label {
                                        Layout.fillWidth: true
                                        elide: Text.ElideRight
                                        color: window.textMuted
                                        font.pixelSize: 10
                                        text: typeof modelData.runtime_seconds === "number" ? "Runtime " + modelData.runtime_seconds + "s · Parent " + (modelData.parent_pid || "—") : "Details unavailable"
                                    }
                                    Label {
                                        Layout.fillWidth: true
                                        elide: Text.ElideRight
                                        color: window.textMuted
                                        font.pixelSize: 10
                                        text: typeof modelData.read_bytes_delta === "number" ? "Sample I/O: " + (modelData.read_bytes_delta / 1048576).toFixed(2) + " MiB read · " + (modelData.written_bytes_delta / 1048576).toFixed(2) + " MiB written" : "I/O unavailable"
                                    }
                                }
                                Label { text: modelData.cpu_percent.toFixed(1) + "%"; color: window.blue; Layout.preferredWidth: 80 }
                                Label { text: (modelData.memory_bytes / 1048576).toFixed(1) + " MiB"; color: window.accent; Layout.preferredWidth: 100 }
                            }
                        }
                    }
                }

                RowLayout {
                    visible: window.activePage === "Gaming"
                    Layout.fillWidth: true
                    Repeater {
                        model: [
                            { title: "CPU", value: systemMonitor.live ? systemMonitor.cpuUsage : "—", tint: window.blue },
                            { title: "RAM", value: systemMonitor.live ? systemMonitor.memoryUsage : "—", tint: window.accent },
                            { title: "PROCESSES", value: systemMonitor.live ? String(systemMonitor.processCount) : "—", tint: window.green }
                        ]
                        delegate: Rectangle {
                            required property var modelData
                            Layout.fillWidth: true
                            Layout.preferredHeight: 76
                            radius: 12
                            color: window.surfaceRaised
                            border.color: window.border
                            ColumnLayout {
                                anchors.fill: parent
                                anchors.margins: 12
                                Label { text: modelData.title; color: window.textMuted; font.pixelSize: 10; font.bold: true }
                                Label { text: modelData.value; color: modelData.tint; font.pixelSize: 18; font.bold: true; Layout.fillWidth: true; elide: Text.ElideRight }
                            }
                        }
                    }
                }
                Rectangle {
                    visible: window.activePage === "Gaming"
                    Layout.fillWidth: true
                    Layout.preferredHeight: 100
                    radius: 12
                    color: window.surfaceRaised
                    border.color: window.border
                    ColumnLayout {
                        anchors.fill: parent
                        anchors.margins: 12
                        Label { text: "GPU TELEMETRY"; color: window.textMuted; font.pixelSize: 10; font.bold: true }
                        Label {
                            Layout.fillWidth: true
                            elide: Text.ElideRight
                            color: window.textPrimary
                            text: {
                                if (!systemMonitor.live) return "Collector unavailable"
                                const readings = systemMonitor.hardwareMetrics.filter(m => m.source === "gpu" && (m.unit === "%" || m.unit === "percent"))
                                return readings.length ? readings.map(m => m.label + ": " + Number(m.value).toFixed(1) + "%").join(" · ") : "No GPU percentage metrics reported"
                            }
                        }
                        Button { text: "Open GPU details"; onClicked: window.activePage = "GPU" }
                    }
                }
                RowLayout {
                    visible: window.activePage === "Gaming"
                    Layout.fillWidth: true
                    Label {
                        Layout.fillWidth: true
                        textFormat: Text.PlainText
                        font.bold: true
                        color: window.textPrimary
                        elide: Text.ElideRight
                        text: {
                            if (!systemMonitor.live) return "Collector unavailable"
                            if (!systemMonitor.hasGamingActivity) return "Live detection unavailable · update the backend"
                            const games = window.activityRows.filter(row => row.category === "Game")
                            return games.length ? games.map(row => row.name).join(" · ") : "No known game process detected"
                        }
                    }
                    ComboBox {
                        id: gamingScope
                        Layout.preferredWidth: 170
                        model: ["All", "Games", "Launchers", "Tools", "PATH inventory"]
                        Accessible.name: "Gaming activity filter"
                        onActivated: window.inventoryFilter = ""
                    }
                }
                Label {
                    visible: window.activePage === "Gaming"
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    text: "Cards show system load. Rows match process names · 100% CPU = one logical core · time = longest running process. PATH entries indicate availability only."
                    color: window.textMuted
                    font.pixelSize: 11
                }

                ColumnLayout {
                    visible: window.activePage === "Settings"
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 12
                    Label { text: "Interface preferences"; color: window.textPrimary; font.pixelSize: 20; font.bold: true }
                    Switch {
                        text: "Show overview history charts"
                        checked: preferences.showCharts
                        onToggled: preferences.showCharts = checked
                    }
                    Switch {
                        text: "Always use compact navigation"
                        checked: preferences.compactSidebar
                        onToggled: preferences.compactSidebar = checked
                    }
                    Switch {
                        text: "Remember window size"
                        checked: preferences.rememberWindowSize
                        onToggled: preferences.rememberWindowSize = checked
                    }
                    Label { text: "Sampling interval"; color: window.textPrimary }
                    ComboBox {
                        model: ["500 ms", "1 second", "2 seconds", "3 seconds"]
                        currentIndex: window.intervals.indexOf(preferences.samplingInterval)
                        onActivated: window.applyInterval(window.intervals[currentIndex])
                    }
                    Label { text: "Accent color"; color: window.textPrimary }
                    ComboBox {
                        model: window.accents
                        currentIndex: Math.max(0, model.indexOf(preferences.accentChoice))
                        onActivated: preferences.accentChoice = currentText
                    }
                    Button {
                        text: "Restore interface defaults"
                        onClicked: window.restoreDefaults()
                    }
                    Label { text: "Preferences are stored locally. No system settings are changed."; color: window.textMuted; wrapMode: Text.WordWrap; Layout.fillWidth: true }
                    Item { Layout.fillHeight: true }
                }

                TextField {
                    visible: inventoryPanel.visible
                    Layout.fillWidth: true
                    placeholderText: "Filter " + window.activePage.toLowerCase() + "…"
                    text: window.inventoryFilter
                    onTextEdited: window.inventoryFilter = text
                    color: window.textPrimary
                    background: Rectangle { radius: 8; color: window.surfaceRaised; border.color: window.border }
                }

                Rectangle {
                    id: inventoryPanel
                    visible: ["Hardware", "Storage", "Disk activity", "Network", "Sensors", "Live metrics", "CPU cores", "GPU", "Cooling", "USB", "Displays", "Gaming", "Wireless", "Diagnostics"].includes(window.activePage)
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    radius: 14
                    color: window.surfaceRaised
                    border.color: window.border

                    ListView {
                        id: inventory
                        anchors.fill: parent
                        anchors.margins: 16
                        clip: true
                        spacing: 10
                        property var sourceRows: !inventoryPanel.visible ? [] : window.activePage === "Hardware" ? [
                            { title: "Processor", detail: systemMonitor.cpuBrand },
                            { title: "Logical processors", detail: String(systemMonitor.cpuCount) },
                            { title: "Swap", detail: systemMonitor.swapUsage },
                            { title: "Kernel", detail: systemMonitor.kernel },
                            { title: "Operating system", detail: systemMonitor.platform },
                            { title: "Uptime", detail: systemMonitor.uptime },
                            { title: "Architecture", detail: systemMonitor.platformDetails.architecture || "Unavailable" },
                            { title: "Motherboard", detail: [systemMonitor.platformDetails.motherboard_vendor, systemMonitor.platformDetails.motherboard_model].filter(Boolean).join(" ") || "Unavailable" },
                            { title: "Firmware", detail: systemMonitor.platformDetails.firmware_version || "Unavailable" },
                            { title: "Power source", detail: systemMonitor.platformDetails.power_source || "Unavailable" },
                            { title: "Battery", detail: typeof systemMonitor.platformDetails.battery_percent === "number" ? systemMonitor.platformDetails.battery_percent + "%" : "Unavailable" }
                        ] : window.activePage === "Storage" ? systemMonitor.disks : window.activePage === "Disk activity" ? systemMonitor.blockDevices.map(d => ({title: d.name + (d.transport ? " · " + d.transport : "") + (d.device_kind ? " · " + d.device_kind : "") + (d.removable === true ? " · Removable" : "") + (d.model ? " · " + d.model : "") + (typeof d.capacity_bytes === "number" ? " · " + (d.capacity_bytes / 1073741824).toFixed(0) + " GiB" : ""), detail: "Read " + window.rateText(d.read_bytes_per_second) + " · Write " + window.rateText(d.write_bytes_per_second) + " · Busy " + (typeof d.busy_percent === "number" ? d.busy_percent.toFixed(1) + "%" : "Unavailable"), busy: d.busy_percent, extra: "Read IOPS " + (typeof d.read_ops_per_second === "number" ? d.read_ops_per_second.toFixed(1) : "—") + " · Write IOPS " + (typeof d.write_ops_per_second === "number" ? d.write_ops_per_second.toFixed(1) : "—") + " · In flight " + (d.in_flight ?? "—"), samples: systemMonitor.diskHistory[d.name] || [], rates: systemMonitor.diskRateHistory[d.name] || ({})})) : window.activePage === "Live metrics" ? systemMonitor.hardwareMetrics.map(m => ({title: m.label, detail: m.source + " · " + Number(m.value).toFixed(2) + " " + m.unit})) : window.activePage === "Sensors" ? systemMonitor.sensors.map(s => ({title: s.label, detail: s.temperature_c.toFixed(1) + " °C"})) : window.activePage === "CPU cores" ? systemMonitor.coreUsage.map((v, i) => ({title: "Logical CPU " + i, load: v, detail: v.toFixed(1) + "%" + (systemMonitor.cpuFrequency[i] > 0 ? " · " + systemMonitor.cpuFrequency[i] + " MHz" : "")})) : window.activePage === "GPU" ? systemMonitor.gpu : window.activePage === "Cooling" ? systemMonitor.cooling : window.activePage === "USB" ? systemMonitor.usb : window.activePage === "Displays" ? systemMonitor.displays : window.activePage === "Gaming" ? window.gamingRows(gamingScope.currentIndex) : window.activePage === "Wireless" ? systemMonitor.wireless : window.activePage === "Diagnostics" ? systemMonitor.diagnostics.concat(systemMonitor.capabilities.map(c => ({title: c.module + " support", detail: c.support}))) : systemMonitor.networks
                        model: sourceRows.filter(row => [row.title, row.name, row.mount_point, row.detail, row.filesystem].filter(Boolean).join(" ").toLowerCase().includes(window.inventoryFilter.toLowerCase()))
                        ScrollBar.vertical: ScrollBar {}
                        delegate: Rectangle {
                            required property var modelData
                            width: inventory.width
                            height: window.activePage === "Disk activity" ? 226 : 82
                            radius: 10
                            color: window.surface
                            border.color: window.border
                            ColumnLayout {
                                anchors.fill: parent
                                anchors.margins: 12
                                Label {
                                    Layout.fillWidth: true
                                    elide: Text.ElideRight
                                    color: window.textPrimary
                                    font.bold: true
                                    textFormat: Text.PlainText
                                    text: modelData.title || modelData.mount_point || modelData.name || "Unknown"
                                }
                                Label {
                                    Layout.fillWidth: true
                                    elide: Text.ElideRight
                                    color: window.textMuted
                                    text: ["Hardware", "Disk activity", "Sensors", "Live metrics", "CPU cores", "GPU", "Cooling", "USB", "Displays", "Gaming", "Wireless", "Diagnostics"].includes(window.activePage) ? modelData.detail :
                                          window.activePage === "Storage" ?
                                          (modelData.filesystem || "Unknown") + " · " +
                                          (modelData.available_bytes / 1073741824).toFixed(1) + " GiB free / " +
                                          (modelData.total_bytes / 1073741824).toFixed(1) + " GiB" :
                                          "RX " + window.rateText(modelData.rx_bytes_per_second) +
                                          " · TX " + window.rateText(modelData.tx_bytes_per_second)
                                }
                                ProgressBar {
                                    visible: window.activePage === "CPU cores"
                                    Layout.fillWidth: true
                                    from: 0
                                    to: 100
                                    value: typeof modelData.load === "number" && isFinite(modelData.load) ? Math.max(0, Math.min(100, modelData.load)) : 0
                                }
                                Canvas {
                                    visible: window.activePage === "Disk activity"
                                    Layout.fillWidth: true
                                    Layout.preferredHeight: 40
                                    property var samples: modelData.samples || []
                                    onSamplesChanged: requestPaint()
                                    onWidthChanged: requestPaint()
                                    onHeightChanged: requestPaint()
                                    onPaint: {
                                        const ctx = getContext("2d")
                                        ctx.clearRect(0, 0, width, height)
                                        ctx.strokeStyle = window.blue
                                        ctx.lineWidth = 2
                                        ctx.beginPath()
                                        let connected = false
                                        for (let i = 0; i < samples.length; ++i) {
                                            const value = samples[i]
                                            if (typeof value !== "number" || !isFinite(value)) {
                                                connected = false
                                                continue
                                            }
                                            const x = width * (60 - samples.length + i) / 59
                                            const y = 2 + (height - 4) * (1 - value / 100)
                                            if (connected) ctx.lineTo(x, y)
                                            else ctx.moveTo(x, y)
                                            connected = true
                                        }
                                        ctx.stroke()
                                    }
                                }
                                Label {
                                    visible: window.activePage === "Disk activity"
                                    text: modelData.extra || ""
                                    color: window.textMuted
                                }
                                Label {
                                    visible: window.activePage === "Disk activity"
                                    text: "Read (blue) / Write (lavender) · shared scale"
                                    color: window.blue
                                }
                                Canvas {
                                    visible: window.activePage === "Disk activity"
                                    Layout.fillWidth: true
                                    Layout.preferredHeight: 40
                                    property var rates: modelData.rates || ({})
                                    onRatesChanged: requestPaint()
                                    onWidthChanged: requestPaint()
                                    onHeightChanged: requestPaint()
                                    onPaint: {
                                        const ctx = getContext("2d")
                                        ctx.clearRect(0, 0, width, height)
                                        const read = rates.read_bytes_per_second || []
                                        const write = rates.write_bytes_per_second || []
                                        let peak = 1
                                        for (const series of [read, write])
                                            for (const value of series)
                                                if (typeof value === "number" && isFinite(value))
                                                    peak = Math.max(peak, value)
                                        function draw(series, color) {
                                            ctx.strokeStyle = color
                                            ctx.lineWidth = 2
                                            ctx.beginPath()
                                            let connected = false
                                            for (let i = 0; i < series.length; ++i) {
                                                const value = series[i]
                                                if (typeof value !== "number" || !isFinite(value)) {
                                                    connected = false
                                                    continue
                                                }
                                                const x = width * (60 - series.length + i) / 59
                                                const y = 2 + (height - 4) * (1 - value / peak)
                                                if (connected) ctx.lineTo(x, y)
                                                else ctx.moveTo(x, y)
                                                connected = true
                                            }
                                            ctx.stroke()
                                        }
                                        draw(read, window.blue)
                                        draw(write, window.accent)
                                    }
                                }
                                Rectangle {
                                    visible: window.activePage === "Storage" || window.activePage === "Disk activity"
                                    Layout.fillWidth: true
                                    height: 5
                                    radius: 3
                                    color: window.border
                                    Rectangle {
                                        height: parent.height
                                        radius: 3
                                        color: window.accent
                                        width: parent.width * (window.activePage === "Disk activity" ? (typeof modelData.busy === "number" ? Math.max(0, Math.min(1, modelData.busy / 100)) : 0) : modelData.total_bytes > 0 ?
                                            Math.max(0, Math.min(1, 1 - modelData.available_bytes / modelData.total_bytes)) : 0)
                                    }
                                }
                            }
                        }
                        Label {
                            anchors.centerIn: parent
                            visible: inventory.count === 0
                            text: window.inventoryFilter.length ? "No matching results" :
                                  window.activePage !== "Gaming" ? "No data reported by the collector" :
                                  !systemMonitor.live ? "Collector unavailable" :
                                  gamingScope.currentIndex === 4 ? "No PATH inventory reported" :
                                  !systemMonitor.hasGamingActivity ? "Live detection unavailable" : "No matching processes running"
                            color: window.textMuted
                        }
                    }
                }

                Item { Layout.fillHeight: true; visible: window.activePage === "Overview" && (window.height < 760 || !window.showOverviewCharts) }

                RowLayout {
                    Layout.fillWidth: true
                    Label { text: "MIZZY MANAGER  /  EVOLUTION 2.0"; color: "#6c7086"; font.pixelSize: 9; font.letterSpacing: 1.1 }
                    Item { Layout.fillWidth: true }
                    Label { text: systemMonitor.live ? "COLLECTOR CONNECTED" : "COLLECTOR OFFLINE"; color: "#6c7086"; font.pixelSize: 9; font.letterSpacing: 0.7 }
                }
            }
        }
    }

    Component.onCompleted: {
        if (preferences.rememberWindowSize)
            restoreWindowSize()
        if (accents.indexOf(preferences.accentChoice) < 0)
            preferences.accentChoice = accents[0]
        applyInterval(preferences.samplingInterval)
        systemMonitor.start()
    }
}
