#if !APP_STORE
import Foundation
import Testing

@testable import FloxxyKit

/// The app that is measured ends with the tool that measures it.
struct OwnerTests {
    private let path = FileManager.default.temporaryDirectory
        .appending(path: "floxxy-owner-\(UUID().uuidString)").path

    @Test func `an owner that ends is noticed`() async throws {
        let file = open(path, O_RDWR | O_CREAT | O_CLOEXEC, 0o600)
        defer { unlink(path) }
        try #require(file >= 0 && flock(file, LOCK_EX | LOCK_NB) == 0)
        let (ends, end) = AsyncStream.makeStream(of: Void.self)
        #expect(Owner.follow(lock: path) { end.finish() })
        // What macOS does when a process ends.
        close(file)
        for await _ in ends {}
    }

    @Test func `an owner that is already gone is noticed at once`() {
        #expect(!Owner.follow(lock: path) {})
        close(open(path, O_RDWR | O_CREAT | O_CLOEXEC, 0o600))
        defer { unlink(path) }
        #expect(!Owner.follow(lock: path) {})
    }
}
#endif
