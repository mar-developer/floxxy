import CoreGraphics
import Foundation

/// Draws the chickens for the picker and About, and remembers each picture.
///
/// The core draws the same turn over and over, so after the first one nothing
/// has to be drawn again. The pictures are kept packed: a few flat colours
/// take up little space, and unpacking is far quicker than drawing.
actor PreviewFrames {
    static let perSecond = 30
    /// How long the core takes for a turn. A test makes sure of it.
    static let turn = 4

    private struct Key: Hashable {
        let id: ChickenId
        let index: Int
    }

    private var packed: [Key: Data] = [:]
    private var boxPx = 0

    static func index(at seconds: Double) -> Int {
        Int(seconds * Double(perSecond)) % (perSecond * turn)
    }

    func pictures(
        of ids: [ChickenId], from core: any Sim.Type, index: Int, boxPx: Int, isTimed: Bool
    ) -> ([(ChickenId, CGImage)], Costs.Seconds?) {
        if boxPx != self.boxPx {
            packed = [:]
            self.boxPx = boxPx
        }
        let costs = isTimed ? Costs() : nil
        let pictures = ids.compactMap { id in
            let pixels = pixels(of: Key(id: id, index: index), from: core, costs: costs)
            return costs.measure(\.previewCopying) {
                pixels.withUnsafeBytes { CGImage.fromCore($0, widthPx: boxPx, heightPx: boxPx) }
            }.map { (id, $0) }
        }
        return (pictures, costs?.seconds)
    }

    /// Gives the memory back once the window is closed.
    func forget() { packed = [:] }

    var count: Int { packed.count }

    private func pixels(of key: Key, from core: any Sim.Type, costs: Costs?) -> Data {
        let known = costs.measure(\.previewCopying) {
            packed[key].flatMap { try? ($0 as NSData).decompressed(using: .lz4) as Data }
        }
        if let known { return known }
        let time = Float(key.index) / Float(Self.perSecond)
        let drawn = costs.measure(\.previewDrawing) {
            Data(core.preview(id: key.id, time: time, boxPx: boxPx, order: .bgra))
        }
        packed[key] = costs.measure(\.previewCopying) {
            try? (drawn as NSData).compressed(using: .lz4) as Data
        }
        return drawn
    }
}
