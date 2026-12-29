import AppKit

// Looking at a running Floxxy from outside. Nothing here can act on anything.

/// One window as the window server lists it. The origin is at the top left.
package struct ListedWindow {
    package let id: Int
    package let owner: String
    /// Empty for the chicken's panels. Readable because this test may record the screen.
    package let title: String
    package let layer: Int
    package let frame: CGRect

    /// Windows on screen now, front to back.
    package static func all(of pid: pid_t? = nil) -> [ListedWindow] {
        let list = CGWindowListCopyWindowInfo(.optionOnScreenOnly, kCGNullWindowID)
        return (list as? [[String: Any]] ?? []).compactMap { entry in
            guard let owner = entry[kCGWindowOwnerPID as String] as? pid_t,
                pid == nil || owner == pid,
                let bounds = entry[kCGWindowBounds as String] as? NSDictionary,
                let frame = CGRect(dictionaryRepresentation: bounds)
            else { return nil }
            return ListedWindow(
                id: entry[kCGWindowNumber as String] as? Int ?? 0,
                owner: entry[kCGWindowOwnerName as String] as? String ?? "?",
                title: entry[kCGWindowName as String] as? String ?? "",
                layer: entry[kCGWindowLayer as String] as? Int ?? 0, frame: frame)
        }
    }
}

/// What a process has used since it started.
package struct Usage {
    package let cpuSeconds: Double
    package let wakeups: UInt64
    package let memoryBytes: UInt64
    private let instructions, cycles, fastCycles: Double
    package let at = ProcessInfo.processInfo.systemUptime

    package init?(of pid: pid_t) {
        var info = rusage_info_v6()
        let result = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) {
                proc_pid_rusage(pid, RUSAGE_INFO_V6, $0)
            }
        }
        guard result == 0 else { return nil }
        // The kernel counts in its own ticks, which are not nanoseconds on Apple silicon.
        var timebase = mach_timebase_info_data_t()
        mach_timebase_info(&timebase)
        let ticks = Double(info.ri_user_time + info.ri_system_time)
        cpuSeconds = ticks * Double(timebase.numer) / Double(timebase.denom) / 1e9
        wakeups = info.ri_interrupt_wkups + info.ri_pkg_idle_wkups
        memoryBytes = info.ri_phys_footprint
        instructions = Double(info.ri_instructions)
        cycles = Double(info.ri_cycles)
        fastCycles = Double(info.ri_pcycles)
    }

    /// "1.23% of one processor core, 45 wakeups a second, 32.1 MiB". The same
    /// work takes about three times as long on a Mac's slow cores, so this also
    /// says how much ran on the fast ones, where the processor counts that.
    package func since(_ start: Usage) -> String {
        let seconds = at - start.at
        let text = String(
            format: "%.2f%% of one processor core, %.1f wakeups a second, %.1f MiB, over %.0f s",
            (cpuSeconds - start.cpuSeconds) / seconds * 100,
            Double(wakeups - start.wakeups) / seconds, Double(memoryBytes) / 1_048_576, seconds)
        guard cycles > start.cycles, fastCycles > 0 else { return text }
        return text
            + String(
                format: ", %.0f million instructions a second, %.0f%% of it on fast cores",
                (instructions - start.instructions) / seconds / 1e6,
                (fastCycles - start.fastCycles) / (cycles - start.cycles) * 100)
    }
}

/// Shares of one processor core, in percent: how much of what was used was
/// the core, how much the app, and how much is left: macOS's timers, events
/// and threads, and whatever the app does not time. It times the first two itself.
package struct Split {
    package var core, previews, copying, moving, showing, all: Double
    package var app: Double { copying + moving + showing }

    package init(_ before: [String: Any], _ after: [String: Any], _ from: Usage, _ to: Usage) {
        let (old, new) = (before["seconds"] as? [String: Double], after["seconds"] as? [String: Double])
        func share(_ parts: String...) -> Double {
            parts.reduce(0) { $0 + (new?[$1] ?? .nan) - (old?[$1] ?? .nan) }
                / (to.at - from.at) * 100
        }
        core = share("step")
        previews = share("previewDrawing")
        copying = share("copy", "previewCopying")
        moving = share("place")
        showing = share("commit")
        all = (to.cpuSeconds - from.cpuSeconds) / (to.at - from.at) * 100
    }

    package var text: String {
        String(
            format: "core %.2f%% and its previews %.2f%%; app %.2f%% (copying pixels %.2f%%, "
                + "moving panels %.2f%%, showing the changes %.2f%%); the rest %.2f%%",
            core, previews, app, copying, moving, showing, all - core - previews - app)
    }
}

/// Where the pointer is and how often a button went down or something was
/// scrolled, in the whole session. macOS tells both without any permission.
package struct HandsNow: Equatable {
    package let pointer: CGPoint
    private let actions: UInt32

    package init(pointer: CGPoint, actions: UInt32) {
        (self.pointer, self.actions) = (pointer, actions)
    }

    /// A click or a scroll alone moves nothing.
    package func hasMoved(since earlier: HandsNow) -> Bool { pointer != earlier.pointer }

    package init() {
        pointer = NSEvent.mouseLocation
        actions = [CGEventType.leftMouseDown, .rightMouseDown, .otherMouseDown, .scrollWheel]
            .reduce(0) {
                $0 &+ CGEventSource.counterForEventType(.combinedSessionState, eventType: $1)
            }
    }
}

/// How busy the whole Mac is, whoever keeps it busy.
package struct MacLoad {
    private let busy: Double
    private let total: Double

    package init() {
        var info = host_cpu_load_info()
        var count = mach_msg_type_number_t(
            MemoryLayout<host_cpu_load_info>.size / MemoryLayout<integer_t>.size)
        _ = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                host_statistics(mach_host_self(), HOST_CPU_LOAD_INFO, $0, &count)
            }
        }
        let (user, system, idle, nice) = info.cpu_ticks
        busy = Double(user) + Double(system) + Double(nice)
        total = busy + Double(idle)
    }

    /// The share of all its cores in use since then, in percent.
    package func since(_ start: MacLoad) -> Double {
        (busy - start.busy) / max(total - start.total, 1) * 100
    }
}
