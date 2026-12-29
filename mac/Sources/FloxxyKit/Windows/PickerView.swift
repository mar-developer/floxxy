import SwiftUI

/// The chicken the user has. The picker, About and the menu all read it here.
@Observable
final class PickerModel {
    struct Row: Identifiable {
        let id: Int
        let breed: String
        /// One place for each of `columns`, empty where the breed has none.
        var cells: [ChickenInfo?]
    }

    /// One row for each breed, in the order the core lists them.
    let rows: [Row]
    private(set) var current: ChickenId
    @ObservationIgnored private let onPick: (ChickenId) -> Void

    static let columns: [Body] = [.hen, .rooster, .chick]

    init(catalog: [ChickenInfo], current: ChickenId, onPick: @escaping (ChickenId) -> Void) {
        var rows: [Row] = []
        for chicken in catalog {
            guard let column = Self.columns.firstIndex(of: chicken.body) else { continue }
            // A second hen of one breed gets a row of her own, not lost.
            if let row = rows.firstIndex(where: {
                $0.breed == chicken.breed && $0.cells[column] == nil
            }) {
                rows[row].cells[column] = chicken
            } else {
                var cells = [ChickenInfo?](repeating: nil, count: Self.columns.count)
                cells[column] = chicken
                rows.append(Row(id: rows.count, breed: chicken.breed, cells: cells))
            }
        }
        self.rows = rows
        self.current = current
        self.onPick = onPick
    }

    func pick(_ id: ChickenId) {
        guard id != current else { return }
        current = id
        onPick(id)
    }

    var currentName: String {
        rows.lazy.flatMap(\.cells).compactMap { $0 }.first { $0.id == current }?.name ?? ""
    }

    /// The nearest chicken in that direction, past any empty places, or the
    /// same one if there is none.
    func neighbour(of id: ChickenId, across: Int, down: Int) -> ChickenId {
        guard across != 0 || down != 0,
            var row = rows.firstIndex(where: { $0.cells.contains { $0?.id == id } }),
            var column = rows[row].cells.firstIndex(where: { $0?.id == id })
        else { return id }
        while true {
            row += down
            column += across
            guard rows.indices.contains(row), Self.columns.indices.contains(column) else {
                return id
            }
            if let next = rows[row].cells[column] { return next.id }
        }
    }
}

extension Body {
    /// The column's heading.
    var title: String {
        switch self {
        case .hen: "Hen"
        case .rooster: "Rooster"
        case .chick: "Chick"
        }
    }
}

struct PickerView: View {
    static let previewPoints: CGFloat = 94
    /// The core leaves a margin around the birds, so their boxes may overlap
    /// the name and the edge of the tile.
    private static let previewRoom: CGFloat = 80
    private static let breedWidth: CGFloat = 122
    private static let tileWidth: CGFloat = 106

    let model: PickerModel
    let player: PreviewPlayer
    let options: DisplayOptions

    /// Where the arrow keys are. It shows once one of them has been used.
    @State private var cursor: ChickenId?
    @FocusState private var hasFocus: Bool

    var body: some View {
        VStack(spacing: 0) {
            headings
            ForEach(model.rows) { row in
                if row.id > 0 {
                    Rectangle().fill(Color.ink.opacity(options.increasesContrast ? 0.6 : Look.line))
                        .frame(height: 1).padding(.vertical, 2)
                }
                HStack(spacing: 4) {
                    Text(row.breed).fontWeight(.semibold)
                        .frame(width: Self.breedWidth, alignment: .leading)
                        .accessibilityHidden(true)
                    ForEach(PickerModel.columns.indices, id: \.self) { column in
                        if let chicken = row.cells[column] {
                            tile(chicken)
                        } else {
                            Color.clear.frame(width: Self.tileWidth, height: 1)
                        }
                    }
                }
            }
        }
        .backgroundPreferenceValue(TileBounds.self) { bounds in
            GeometryReader { space in
                plate(bounds[model.current].map { space[$0] })
                if hasFocus, let cursor, let anchor = bounds[cursor] { ring(space[anchor]) }
            }
        }
        .padding(.top, GlassWindow.titleBarHeight + 6)
        .padding([.horizontal, .bottom], 14)
        .fixedSize()
        .focusable()
        .focused($hasFocus)
        .focusEffectDisabled()
        .onAppear { hasFocus = true }
        .onKeyPress(.leftArrow) { move(across: -1) }
        .onKeyPress(.rightArrow) { move(across: 1) }
        .onKeyPress(.upArrow) { move(down: -1) }
        .onKeyPress(.downArrow) { move(down: 1) }
        .onKeyPress(.return) { choose() }
        .onKeyPress(.space) { choose() }
    }

    private var headings: some View {
        HStack(spacing: 4) {
            Color.clear.frame(width: Self.breedWidth, height: 1)
            ForEach(PickerModel.columns, id: \.self) { column in
                Text(column.title).font(.subheadline.weight(.semibold))
                    .foregroundStyle(.primary.opacity(options.increasesContrast ? 1 : Look.quietText))
                    .frame(width: Self.tileWidth)
            }
        }
        .padding(.bottom, 6)
        .accessibilityHidden(true)
    }

    private func tile(_ chicken: ChickenInfo) -> some View {
        let isCurrent = chicken.id == model.current
        return Button {
            cursor = nil
            model.pick(chicken.id)
        } label: {
            VStack(spacing: 5) {
                PreviewView(id: chicken.id, player: player)
                    .frame(width: Self.previewPoints, height: Self.previewPoints)
                    .frame(height: Self.previewRoom)
                Text(chicken.name)
                    .fontWeight(isCurrent ? .semibold : .medium)
                    .foregroundStyle(isCurrent ? AnyShapeStyle(.white) : AnyShapeStyle(.primary))
                    .padding(.horizontal, 9).padding(.vertical, 2)
                    .background(Color.accent.opacity(isCurrent ? 1 : 0), in: .capsule)
                    .animation(Look.fade, value: isCurrent)
            }
            .padding(.vertical, 8)
            .frame(width: Self.tileWidth)
        }
        .buttonStyle(TileStyle(isCurrent: isCurrent, options: options))
        .anchorPreference(key: TileBounds.self, value: .bounds) { [chicken.id: $0] }
        .onHover { player.point(at: chicken.id, $0) }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("\(chicken.name), \(chicken.breed) \(chicken.body.title.lowercased())")
        .accessibilityAddTraits(isCurrent ? [.isButton, .isSelected] : .isButton)
        .accessibilityAction { model.pick(chicken.id) }
    }

    /// The one plate, behind the chicken the user has. It slides from wherever
    /// it is, so quick picks never queue up. With less motion it fades over.
    @ViewBuilder private func plate(_ frame: CGRect?) -> some View {
        if let frame {
            let shape = RoundedRectangle(cornerRadius: 12, style: .continuous)
            let plate = shape.fill(Color.ink.opacity(Look.chosen))
                .overlay {
                    if options.increasesContrast { shape.strokeBorder(.primary, lineWidth: 2) }
                }
                .frame(width: frame.width, height: frame.height)
                .offset(x: frame.minX, y: frame.minY)
            if options.reducesMotion {
                plate.id(model.current).transition(.opacity)
                    .animation(Look.fade, value: model.current)
            } else {
                plate.animation(Look.slide, value: model.current)
            }
        }
    }

    private func ring(_ frame: CGRect) -> some View {
        RoundedRectangle(cornerRadius: 12, style: .continuous)
            .strokeBorder(.primary.opacity(0.65), lineWidth: 2)
            .frame(width: frame.width, height: frame.height)
            .offset(x: frame.minX, y: frame.minY)
    }

    private func move(across: Int = 0, down: Int = 0) -> KeyPress.Result {
        cursor = model.neighbour(of: cursor ?? model.current, across: across, down: down)
        return .handled
    }

    private func choose() -> KeyPress.Result {
        model.pick(cursor ?? model.current)
        return .handled
    }
}

private struct TileBounds: PreferenceKey {
    static let defaultValue: [ChickenId: Anchor<CGRect>] = [:]
    static func reduce(value: inout Value, nextValue: () -> Value) {
        value.merge(nextValue()) { $1 }
    }
}

private struct TileStyle: ButtonStyle {
    let isCurrent: Bool
    let options: DisplayOptions
    @State private var isHovered = false

    func makeBody(configuration: Configuration) -> some View {
        let shape = RoundedRectangle(cornerRadius: 12, style: .continuous)
        configuration.label
            .background(Color.ink.opacity(fill(configuration.isPressed)), in: shape)
            .contentShape(shape)
            .scaleEffect(configuration.isPressed && !options.reducesMotion ? 0.97 : 1)
            .animation(.easeOut(duration: 0.1), value: configuration.isPressed)
            .animation(.easeOut(duration: 0.12), value: isHovered)
            .onHover { isHovered = $0 }
    }

    private func fill(_ isPressed: Bool) -> Double {
        if isPressed { return Look.chosen }
        // The plate is already behind the chosen one.
        return isHovered && !isCurrent ? Look.hovered : 0
    }
}
