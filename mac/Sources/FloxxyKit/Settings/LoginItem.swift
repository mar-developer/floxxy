import ServiceManagement

public enum LoginItemState: String, Sendable {
    case off
    case on
    /// macOS is waiting for the user to allow it in System Settings.
    case needsApproval
}

/// Starting with the Mac. macOS holds the answer, because the user can also
/// change it in System Settings.
public protocol LoginItem: AnyObject {
    var state: LoginItemState { get }
    func turnOn() throws
    func turnOff() throws
    func openSystemSettings()
}

public final class SystemLoginItem: LoginItem {
    public init() {}

    public var state: LoginItemState {
        switch SMAppService.mainApp.status {
        case .enabled: .on
        case .requiresApproval: .needsApproval
        default: .off
        }
    }

    public func turnOn() throws { try SMAppService.mainApp.register() }
    public func turnOff() throws { try SMAppService.mainApp.unregister() }
    public func openSystemSettings() { SMAppService.openSystemSettingsLoginItems() }
}
