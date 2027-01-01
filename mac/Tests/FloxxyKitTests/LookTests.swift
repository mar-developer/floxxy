import AppKit
import SwiftUI
import Testing

import FloxxyCore
@testable import FloxxyKit

/// Draws Floxxy's windows into images without showing them. Set
/// FLOXXY_LOOK_FOLDER to keep the images and see what they look like.
///
/// The glass is made by the window server from what is behind the window, so
/// these images show the solid surface that stands in for it.
@MainActor
struct LookTests {
    private let core = RustSim.self

    private func model(_ current: UInt16 = 0) -> PickerModel {
        PickerModel(catalog: core.catalog(), current: ChickenId(current)) { _ in }
    }

    // The limit includes waiting for the other tests: all share the main thread.
    @Test(.timeLimit(.minutes(3)), arguments: ["light", "dark"], [false, true])
    func `the windows and the menu's rows have something to show`(theme: String, contrast: Bool)
        async throws
    {
        let options = DisplayOptions(reducesTransparency: true, increasesContrast: contrast)
        let ending = contrast ? "\(theme)-high-contrast" : theme
        let player = PreviewPlayer(core: core, points: PickerView.previewPoints, options: options)
        let picker = PickerView(model: model(5), player: player, options: options)
        // The window has to exist before its chickens are drawn.
        let pickerWindow = GlassWindow(title: "Pick a chicken", content: picker, options: options)
        pickerWindow.contentView?.layoutSubtreeIfNeeded()
        while !player.isComplete { try await Task.sleep(for: .milliseconds(20)) }
        try draw(
            pickerWindow, as: "picker-\(ending)", dark: theme == "dark", contrast: contrast)

        let one = PreviewPlayer(core: core, points: AboutView.previewPoints, options: options)
        let about = AboutView(version: "1.0.0", model: model(), player: one, options: options) { _ in }
        let aboutWindow = GlassWindow(title: "About Floxxy", content: about, options: options)
        aboutWindow.contentView?.layoutSubtreeIfNeeded()
        while !one.isComplete { try await Task.sleep(for: .milliseconds(20)) }
        try draw(
            aboutWindow, as: "about-\(ending)", dark: theme == "dark", contrast: contrast)

        let actions = PretendMenuActions()
        let menu = StatusMenu(actions: actions, hotKey: .standard, options: options)
        // Until then the menu decides where its rows are.
        menu.menu.items.forEach { $0.view = nil }
        let rows = NSView(frame: NSRect(x: 0, y: 0, width: 250, height: 120))
        for (index, row) in [menu.login, menu.size, menu.volume, menu.sounds].enumerated() {
            row.setFrameOrigin(NSPoint(x: 0, y: index * 30))
            rows.addSubview(row)
        }
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 250, height: 120), styleMask: .borderless,
            backing: .buffered, defer: true)
        window.contentView = rows
        try draw(window, as: "menu-rows-\(ending)", dark: theme == "dark", contrast: contrast)
    }

    private func draw(_ window: NSWindow, as name: String, dark: Bool, contrast: Bool) throws {
        let appearance: NSAppearance.Name =
            contrast
            ? (dark ? .accessibilityHighContrastDarkAqua : .accessibilityHighContrastAqua)
            : (dark ? .darkAqua : .aqua)
        window.appearance = NSAppearance(named: appearance)
        // The whole window, with its title and buttons.
        let content = try #require(window.contentView)
        let view = window.styleMask.contains(.titled) ? content.superview ?? content : content
        view.layoutSubtreeIfNeeded()
        let image = try #require(view.bitmapImageRepForCachingDisplay(in: view.bounds))
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: image)
        window.effectiveAppearance.performAsCurrentDrawingAppearance {
            NSColor.windowBackgroundColor.setFill()
            view.bounds.fill()
        }
        NSGraphicsContext.restoreGraphicsState()
        view.cacheDisplay(in: view.bounds, to: image)
        #expect(!window.isVisible)
        #expect(image.pixelsWide > 200 && image.pixelsHigh > 100)
        if let folder = ProcessInfo.processInfo.environment["FLOXXY_LOOK_FOLDER"] {
            try image.representation(using: .png, properties: [:])?
                .write(to: URL(filePath: folder).appending(path: "\(name).png"))
        }
    }

    @Test func `the menu bar icon is sharp on every screen and follows the menu bar's colour`() throws {
        let folder = URL(filePath: #filePath).appending(path: "../../../../art/icon/mac").standardized
        let bundle = try #require(Bundle(url: folder))
        let icon = try #require(MenuBarIcon.load(from: bundle))
        #expect(icon.isTemplate && icon.size == NSSize(width: 18, height: 18))
        #expect(icon.representations.map(\.pixelsWide).sorted() == [18, 36, 54])
    }

    @Test func `with less motion nothing wakes up unless a chicken is pointed at`() async throws {
        let still = PreviewPlayer(
            core: core, points: 20, options: DisplayOptions(reducesMotion: true))
        still.play()
        #expect(!still.isTicking)
        still.point(at: ChickenId(2), true)
        #expect(still.isTicking)
        still.point(at: ChickenId(2), false)
        #expect(!still.isTicking)
        let moving = PreviewPlayer(core: core, points: 20, options: DisplayOptions())
        moving.play()
        #expect(moving.isTicking)
        moving.stop()
        #expect(!moving.isTicking)
    }

    @Test func `the chickens are drawn for the screen the window is on`() async throws {
        let player = PreviewPlayer(core: core, points: 20, options: DisplayOptions())
        let layer = CALayer()
        func width() -> Int { layer.contents.map { ($0 as! CGImage).width } ?? 0 }
        for scale: CGFloat in [1, 2] {
            player.scale = { scale }
            if scale == 1 { player.attach(layer, to: ChickenId(1)) } else { player.scaleChanged() }
            for _ in 0..<500 where width() != Int(20 * scale) {
                try await Task.sleep(for: .milliseconds(5))
            }
            #expect(width() == Int(20 * scale))
        }
    }

    @Test func `a chicken is drawn once for each moment of the turn`() async throws {
        let turn = PreviewFrames.turn
        for info in RustSim.catalog() {
            func pixels(_ time: Float) -> [UInt8] {
                RustSim.preview(id: info.id, time: time, boxPx: 40, order: .bgra)
            }
            #expect(pixels(0.5) == pixels(0.5 + Float(turn)))
            #expect(pixels(0.5) != pixels(0.5 + Float(turn) / 2))
        }
        #expect(PreviewFrames.index(at: Double(turn) + 0.51) == PreviewFrames.index(at: 0.51))

        let frames = PreviewFrames()
        let ids = [ChickenId(0), ChickenId(5)]
        func picture(_ index: Int) async throws -> Data {
            let (pictures, _) = await frames.pictures(
                of: ids, from: RustSim.self, index: index, boxPx: 40, isTimed: false)
            #expect(pictures.map(\.0) == ids)
            return try #require(pictures[1].1.dataProvider?.data as Data?)
        }
        let first = try await picture(15)
        #expect(await frames.count == 2)
        #expect(try await picture(15) == first)
        #expect(first == Data(RustSim.preview(id: ids[1], time: 0.5, boxPx: 40, order: .bgra)))
        #expect(await frames.count == 2)
        #expect(try await picture(45) != first)
        await frames.forget()
        #expect(await frames.count == 0)
    }

    // MARK: Glass

    @Test func `a window is glass unless the user asked for something solid`() {
        let glass = GlassSheet(content: NSView(), options: DisplayOptions())
        if #available(macOS 26, *) { #expect(glass.kind == .glass) } else {
            #expect(glass.kind == .material)
        }
        for options in [
            DisplayOptions(reducesTransparency: true), DisplayOptions(increasesContrast: true),
        ] {
            #expect(GlassSheet(content: NSView(), options: options).kind == .solid)
        }
    }

    @Test func `white on the accent colour is easy to read`() throws {
        func light(_ part: CGFloat) -> Double {
            part <= 0.04045 ? part / 12.92 : pow((part + 0.055) / 1.055, 2.4)
        }
        let red = try #require(Look.accent.usingColorSpace(.sRGB))
        let luminance =
            0.2126 * light(red.redComponent) + 0.7152 * light(red.greenComponent)
            + 0.0722 * light(red.blueComponent)
        #expect(1.05 / (luminance + 0.05) >= 4.5)
    }

    // MARK: The picker

    @Test func `the picker has a row for each breed with its hen, rooster and chick`() {
        let rows = model().rows
        #expect(rows.count == 4)
        for row in rows {
            #expect(row.cells.map { $0?.body } == [.hen, .rooster, .chick])
            #expect(row.cells.allSatisfy { $0?.breed == row.breed })
        }
    }

    @Test func `a breed can lack a body, come out of order or have two hens`() {
        func chicken(_ id: UInt16, _ breed: String, _ body: Body) -> ChickenInfo {
            ChickenInfo(id: ChickenId(id), name: "\(id)", breed: breed, body: body)
        }
        let catalog = [
            chicken(0, "A", .chick), chicken(1, "B", .rooster), chicken(2, "A", .hen),
            chicken(3, "C", .chick), chicken(4, "A", .hen),
        ]
        let model = PickerModel(catalog: catalog, current: ChickenId(3)) { _ in }
        #expect(model.rows.map(\.breed) == ["A", "B", "C", "A"])
        #expect(
            model.rows.map { $0.cells.map { $0?.id.value } }
                == [[2, nil, 0], [nil, 1, nil], [nil, nil, 3], [4, nil, nil]])
        #expect(model.currentName == "3")
        // Past the empty places, and nowhere if there is nothing beyond them.
        #expect(model.neighbour(of: ChickenId(2), across: 1, down: 0) == ChickenId(0))
        #expect(model.neighbour(of: ChickenId(0), across: 0, down: 1) == ChickenId(3))
        #expect(model.neighbour(of: ChickenId(1), across: -1, down: 0) == ChickenId(1))
        #expect(PickerModel(catalog: [], current: ChickenId(0)) { _ in }.rows.isEmpty)
    }

    @Test func `the arrow keys move between neighbours and stop at the edges`() {
        let model = model()
        let grid = model.rows.map { $0.cells.compactMap { $0?.id } }
        #expect(model.neighbour(of: grid[1][1], across: 1, down: 0) == grid[1][2])
        #expect(model.neighbour(of: grid[1][1], across: 0, down: -1) == grid[0][1])
        #expect(model.neighbour(of: grid[0][0], across: -1, down: 0) == grid[0][0])
        #expect(model.neighbour(of: grid[3][2], across: 0, down: 1) == grid[3][2])
    }

    @Test func `picking tells the app once`() {
        var picked: [ChickenId] = []
        let model = PickerModel(catalog: core.catalog(), current: ChickenId(0)) { picked.append($0) }
        model.pick(ChickenId(3))
        model.pick(ChickenId(3))
        #expect(picked == [ChickenId(3)])
        #expect(model.currentName == core.catalog().first { $0.id == ChickenId(3) }?.name)
    }

    // MARK: The menu's switches

    @Test func `a switch acts on release, and not if the pointer was dragged off`() throws {
        var presses = 0
        let row = SwitchRow("Sounds", options: DisplayOptions()) { presses += 1 }
        func mouse(_ type: NSEvent.EventType, x: CGFloat) throws -> NSEvent {
            try #require(
                NSEvent.mouseEvent(
                    with: type, location: NSPoint(x: x, y: 10), modifierFlags: [], timestamp: 0,
                    windowNumber: 0, context: nil, eventNumber: 0, clickCount: 1, pressure: 1))
        }
        row.mouseDown(with: try mouse(.leftMouseDown, x: 20))
        #expect(presses == 0)
        row.mouseUp(with: try mouse(.leftMouseUp, x: 20))
        #expect(presses == 1)
        row.mouseDown(with: try mouse(.leftMouseDown, x: 20))
        row.mouseDragged(with: try mouse(.leftMouseDragged, x: 900))
        row.mouseUp(with: try mouse(.leftMouseUp, x: 900))
        #expect(presses == 1)
    }

    @Test(arguments: ["\r", " "]) func `Return and Space press a switch once`(key: String) throws {
        var presses = 0
        let row = SwitchRow("Sounds", options: DisplayOptions()) { presses += 1 }
        row.keyDown(
            with: try #require(
                NSEvent.keyEvent(
                    with: .keyDown, location: .zero, modifierFlags: [], timestamp: 0,
                    windowNumber: 0, context: nil, characters: key,
                    charactersIgnoringModifiers: key, isARepeat: false, keyCode: 0)))
        #expect(presses == 1)
    }
}
