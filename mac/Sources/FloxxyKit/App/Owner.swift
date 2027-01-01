#if !APP_STORE
import Foundation

/// For a launch that must not outlive whoever asked for it, as when the app is
/// measured. The owner keeps a file locked. macOS lets go of the lock when the
/// owner ends, however it ends.
enum Owner {
    /// Calls `whenGone` on a thread of its own once the lock is free. Returns
    /// false if there is no owner any more, and then never calls it.
    static func follow(lock path: String, whenGone: @escaping @Sendable () -> Void) -> Bool {
        let file = open(path, O_RDONLY | O_CLOEXEC)
        guard file >= 0 else { return false }
        guard flock(file, LOCK_SH | LOCK_NB) != 0, errno == EWOULDBLOCK else {
            close(file)
            return false
        }
        Thread.detachNewThread {
            // A signal can end the wait early.
            while flock(file, LOCK_SH) != 0, errno == EINTR {}
            close(file)
            whenGone()
        }
        return true
    }
}
#endif
