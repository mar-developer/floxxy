import CoreGraphics
import Foundation
import Testing
import Watching

struct RunningCopyTests {
    private let sleep = URL(filePath: "/bin/sleep")

    @Test func `only the very program that was started gets a signal`() throws {
        let process = Process()
        process.executableURL = sleep
        process.arguments = ["30"]
        try process.run()
        defer { if process.isRunning { process.terminate() } }
        let copy = try #require(RunningCopy(process.processIdentifier, of: sleep))
        #expect(copy.isRunning)
        #expect(RunningCopy(process.processIdentifier, of: URL(filePath: "/bin/ls")) == nil)
        #expect(RunningCopy(process.processIdentifier, of: URL(filePath: "/nowhere")) == nil)

        #expect(copy.signal(SIGTERM))
        process.waitUntilExit()
        #expect(process.terminationReason == .uncaughtSignal)
        #expect(!copy.isRunning)
        #expect(!copy.signal(SIGTERM))
    }

    /// 0 and -1 would reach far more than one program.
    @Test func `numbers that are not one program are refused`() {
        for pid in [0, -1, 1, getpid(), .max] {
            #expect(RunningCopy(pid, of: sleep) == nil)
        }
    }
}

struct HandsTests {
    @Test func `a click in place is not a movement`() {
        let start = HandsNow(pointer: CGPoint(x: 5, y: 5), actions: 1)
        let clicked = HandsNow(pointer: CGPoint(x: 5, y: 5), actions: 2)
        let moved = HandsNow(pointer: CGPoint(x: 6, y: 5), actions: 1)
        #expect(clicked != start && !clicked.hasMoved(since: start))
        #expect(moved != start && moved.hasMoved(since: start))
    }
}
