import AppKit
import SwiftUI

/// Keeps the chickens in Floxxy's windows moving. They are drawn away from the
/// main thread, so the chicken on the desktop never waits for them.
///
/// If the user wants less motion they stand still, except for the one under
/// the pointer.
final class PreviewPlayer {
    let frames = PreviewFrames()
    private let core: any Sim.Type
    private let points: CGFloat
    private let options: DisplayOptions
    private var shown: [(layer: CALayer, id: ChickenId)] = []
    private var pointedAt: ChickenId?
    /// How many pixels a point has on the screen the window is on.
    var scale: () -> CGFloat = { 2 }
    private let costs: Costs?
    private var isPlaying = false
    private var timer: Timer?
    private var startedAt = 0.0
    private var isDrawing = false
    /// A chicken was added while the others were being drawn.
    private var isIncomplete = false

    init(core: any Sim.Type, points: CGFloat, options: DisplayOptions, costs: Costs? = nil) {
        self.core = core
        self.costs = costs
        self.points = points
        self.options = options
    }

    func attach(_ layer: CALayer, to id: ChickenId) {
        if let index = shown.firstIndex(where: { $0.layer === layer }) {
            guard shown[index].id != id else { return }
            shown[index].id = id
        } else {
            shown.append((layer, id))
        }
        drawAll()
    }

    /// The window is on a sharper screen now, or a less sharp one.
    func scaleChanged() { drawAll() }

    private func drawAll() {
        isIncomplete = true
        drawFrame()
    }

    /// Every chicken has been drawn at least once.
    var isComplete: Bool { !shown.isEmpty && shown.allSatisfy { $0.layer.contents != nil } }

    func point(at id: ChickenId, _ isPointing: Bool) {
        if isPointing { pointedAt = id } else if pointedAt == id { pointedAt = nil }
        updateTimer()
    }

    func play() {
        guard !isPlaying else { return }
        isPlaying = true
        startedAt = ProcessInfo.processInfo.systemUptime
        updateTimer()
    }

    func stop() {
        isPlaying = false
        updateTimer()
        Task { await frames.forget() }
    }

    /// Whether it is waking up to draw. For the tests.
    var isTicking: Bool { timer != nil }

    /// Runs only while something should move.
    private func updateTimer() {
        let reducesMotion = withObservationTracking {
            options.reducesMotion
        } onChange: { [weak self] in
            // Called just before the change, so look again after it.
            Task { @MainActor in self?.updateTimer() }
        }
        guard isPlaying, !reducesMotion || pointedAt != nil else {
            timer?.invalidate()
            timer = nil
            return
        }
        guard timer == nil else { return }
        let timer = Timer(timeInterval: 1 / Double(PreviewFrames.perSecond), repeats: true) { [weak self] _ in
            MainActor.assumeIsolated { self?.drawFrame() }
        }
        RunLoop.main.add(timer, forMode: .common)
        self.timer = timer
    }

    private func drawFrame() {
        // If the last frame is still being drawn, skip one instead of piling up.
        guard !isDrawing, !shown.isEmpty else { return }
        isDrawing = true
        // With less motion a new chicken still has to be drawn once.
        let onlyPointedAt = options.reducesMotion && !isIncomplete
        isIncomplete = false
        let time = timer == nil ? 0 : ProcessInfo.processInfo.systemUptime - startedAt
        let ids = onlyPointedAt ? [pointedAt].compactMap { $0 } : Array(Set(shown.map(\.id)))
        let boxPx = Int((points * scale()).rounded(.up))
        Task {
            let (pictures, spent) = await frames.pictures(
                of: ids, from: core, index: PreviewFrames.index(at: time), boxPx: boxPx,
                isTimed: costs != nil)
            if let costs, let spent {
                costs.seconds.previewDrawing += spent.previewDrawing
                costs.seconds.previewCopying += spent.previewCopying
            }
            CATransaction.begin()
            CATransaction.setDisableActions(true)
            for (id, image) in pictures {
                for place in shown where place.id == id { place.layer.contents = image }
            }
            CATransaction.commit()
            isDrawing = false
            if isIncomplete { drawFrame() }
        }
    }
}

/// One moving chicken.
struct PreviewView: NSViewRepresentable {
    let id: ChickenId
    let player: PreviewPlayer

    func makeNSView(context: Context) -> NSView {
        let view = PassiveView()
        view.wantsLayer = true
        view.layerContentsRedrawPolicy = .never
        view.setAccessibilityElement(false)
        attach(view)
        return view
    }

    func updateNSView(_ view: NSView, context: Context) { attach(view) }

    private func attach(_ view: NSView) {
        guard let layer = view.layer else { return }
        layer.contentsGravity = .resizeAspect
        player.attach(layer, to: id)
    }
}

/// Leaves clicks to the button around it.
private final class PassiveView: NSView {
    override func hitTest(_ point: NSPoint) -> NSView? { nil }
}
