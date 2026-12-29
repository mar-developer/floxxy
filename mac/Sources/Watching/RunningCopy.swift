import Darwin
import Foundation

/// One running copy of a program, known by its number, where it was started
/// from and when. The only thing here that can send a signal, because a wrong
/// number is dangerous: to macOS, 0 means everything started together with
/// this tool, and -1 everything the user runs.
package struct RunningCopy: Equatable {
    package let pid: pid_t
    private let path: String
    private let seconds, microseconds: UInt64

    /// Nothing unless this number belongs to a program from inside this app, or
    /// to this very program.
    package init?(_ pid: pid_t, of program: URL) {
        guard let place = Self.resolved(program.path), let copy = Self(pid),
            copy.path == place || copy.path.hasPrefix(place + "/Contents/MacOS/")
        else { return nil }
        self = copy
    }

    private init?(_ pid: pid_t) {
        guard pid > 1, pid != getpid() else { return nil }
        var path = [UInt8](repeating: 0, count: Int(MAXPATHLEN) * 4)
        var info = proc_bsdinfo()
        let size = Int32(MemoryLayout<proc_bsdinfo>.size)
        guard proc_pidpath(pid, &path, UInt32(path.count)) > 0,
            proc_pidinfo(pid, PROC_PIDTBSDINFO, 0, &info, size) == size,
            info.pbi_status != UInt32(SZOMB),
            let place = Self.resolved(String(decoding: path.prefix { $0 != 0 }, as: UTF8.self))
        else { return nil }
        self.pid = pid
        self.path = place
        seconds = info.pbi_start_tvsec
        microseconds = info.pbi_start_tvusec
    }

    private static func resolved(_ path: String) -> String? {
        guard let real = realpath(path, nil) else { return nil }
        defer { free(real) }
        return String(cString: real)
    }

    /// Still this one, and not another that was given its number since.
    package var isRunning: Bool { Self(pid) == self }

    /// Says no, and sends nothing, if it is gone.
    package func signal(_ number: Int32) -> Bool { isRunning && kill(pid, number) == 0 }
}
