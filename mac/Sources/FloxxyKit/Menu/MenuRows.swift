import AppKit

/// A row in the menu with a control in it. Clicking it leaves the menu open,
/// so the user sees the control change.
class MenuRow: NSView {
    private static let height: CGFloat = 30
    /// The menu is at least this wide.
    private static let width: CGFloat = 250

    /// Where AppKit starts the words of its own items. It moves them all over
    /// when one of them has a tick. AppKit does not say how far, so these are
    /// measured on macOS 15, 26 and 27.
    private static func textInset(besideTick: Bool) -> CGFloat {
        if #available(macOS 27, *) { return besideTick ? 29 : 16 }
        if #available(macOS 26, *) { return besideTick ? 23 : 16 }
        return besideTick ? 23 : 14
    }
    static let trailingInset: CGFloat = 14

    private var leading: NSLayoutConstraint?

    /// Another item in the menu has a tick, so this one moves over with it.
    var isBesideTick = false {
        didSet { leading?.constant = Self.textInset(besideTick: isBesideTick) }
    }

    init() {
        super.init(frame: NSRect(x: 0, y: 0, width: Self.width, height: Self.height))
        autoresizingMask = .width
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("Not made from a nib") }

    fileprivate func add(_ title: String, _ control: NSView) {
        let label = RowLabel(labelWithString: title)
        label.font = .menuFont(ofSize: 0)
        label.textColor = RowLabel.plainText
        label.setAccessibilityElement(false)
        place(label)
        place(control)
        start(with: label)
        NSLayoutConstraint.activate([
            control.trailingAnchor.constraint(
                equalTo: trailingAnchor, constant: -Self.trailingInset),
        ])
    }

    fileprivate func start(with view: NSView) {
        leading = view.leadingAnchor.constraint(
            equalTo: leadingAnchor, constant: Self.textInset(besideTick: isBesideTick))
        leading?.isActive = true
    }

    fileprivate func place(_ view: NSView) {
        view.translatesAutoresizingMaskIntoConstraints = false
        addSubview(view)
        view.centerYAnchor.constraint(equalTo: centerYAnchor).isActive = true
    }

    // MARK: The keyboard

    /// The arrow keys have reached this row, or left it.
    var isHighlighted = false {
        didSet { if isHighlighted != oldValue { needsDisplay = true } }
    }

    // Not before, or the menu opens with its first row highlighted.
    override var acceptsFirstResponder: Bool { isHighlighted }

    /// Left and right change the control. Everything else is the menu's.
    fileprivate func adjust(by step: Int) {}

    /// Return and Space. AppKit leaves these to an item's own view. False if
    /// the row has no use for them.
    fileprivate func press() -> Bool { false }

    override func keyDown(with event: NSEvent) {
        switch event.specialKey {
        case .leftArrow: adjust(by: -1)
        case .rightArrow: adjust(by: 1)
        case .carriageReturn, .enter: if !press() { super.keyDown(with: event) }
        default:
            if event.characters == " ", press() { return }
            super.keyDown(with: event)
        }
    }

    fileprivate var fill: Double { isHighlighted ? Look.hovered : 0 }

    override func draw(_ dirtyRect: NSRect) {
        guard fill > 0 else { return }
        NSColor.labelColor.withAlphaComponent(fill).setFill()
        NSBezierPath(roundedRect: bounds.insetBy(dx: 5, dy: 1), xRadius: 7, yRadius: 7).fill()
    }
}

/// Without vibrancy, which would make it paler than the other items.
private final class RowLabel: NSTextField {
    override var allowsVibrancy: Bool { false }

    /// The usual text colour as it is outside a menu. Inside one it is meant
    /// to be drawn with vibrancy, and too pale without it.
    static let plainText = NSColor(name: nil) { appearance in
        let names: [NSAppearance.Name] = [
            .aqua, .darkAqua, .accessibilityHighContrastAqua, .accessibilityHighContrastDarkAqua,
        ]
        let plain = appearance.bestMatch(from: names).flatMap(NSAppearance.init(named:))
        var colour = NSColor.labelColor
        (plain ?? appearance).performAsCurrentDrawingAppearance {
            colour = NSColor.labelColor.usingColorSpace(.sRGB) ?? .labelColor
        }
        return colour
    }
}

/// Something to turn on or off.
final class SwitchRow: MenuRow {
    private let title: String
    private let toggle: SwitchView
    private let onToggle: () -> Void
    private var isPressed = false {
        didSet {
            guard isPressed != oldValue else { return }
            toggle.isPressed = isPressed
            needsDisplay = true
        }
    }

    init(_ title: String, options: DisplayOptions, onToggle: @escaping () -> Void) {
        self.title = title
        self.onToggle = onToggle
        toggle = SwitchView(options: options)
        super.init()
        add(title, toggle)
        setAccessibilityElement(true)
        setAccessibilityRole(.checkBox)
        setAccessibilitySubrole(.switch)
        setAccessibilityLabel(title)
    }

    var isOn: Bool { toggle.isOn }

    func show(_ isOn: Bool) {
        toggle.set(isOn, animated: window != nil)
        setAccessibilityValue(isOn)
    }

    override fileprivate var fill: Double { isPressed ? Look.chosen : super.fill }

    // Shows the press at once, acts on release, and lets go if the pointer
    // is dragged off first.
    override func mouseDown(with event: NSEvent) { isPressed = true }
    override func mouseDragged(with event: NSEvent) { isPressed = isInside(event) }
    override func mouseUp(with event: NSEvent) {
        isPressed = false
        if isInside(event) { onToggle() }
    }

    private func isInside(_ event: NSEvent) -> Bool {
        bounds.contains(convert(event.locationInWindow, from: nil))
    }

    override func hitTest(_ point: NSPoint) -> NSView? {
        super.hitTest(point) == nil ? nil : self
    }

    override fileprivate func press() -> Bool { accessibilityPerformPress() }

    override func accessibilityPerformPress() -> Bool {
        onToggle()
        return true
    }
}

/// The switch itself. The system's own cannot be given a colour in AppKit.
final class SwitchView: NSView {
    private static let size = NSSize(width: 34, height: 20)
    private static let gap: CGFloat = 2

    private(set) var isOn = false
    private let options: DisplayOptions
    private let track = CALayer()
    private let knob = CALayer()

    var isPressed = false {
        didSet { layOut(animated: true) }
    }

    init(options: DisplayOptions) {
        self.options = options
        super.init(frame: NSRect(origin: .zero, size: Self.size))
        wantsLayer = true
        track.frame = bounds
        track.cornerRadius = Self.size.height / 2
        knob.backgroundColor = .white
        knob.shadowColor = .black
        knob.shadowOpacity = 0.25
        knob.shadowRadius = 1
        knob.shadowOffset = CGSize(width: 0, height: -0.5)
        layer?.addSublayer(track)
        layer?.addSublayer(knob)
        layOut(animated: false)
        setAccessibilityElement(false)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("Not made from a nib") }

    override var intrinsicContentSize: NSSize { Self.size }
    override var wantsUpdateLayer: Bool { true }

    func set(_ isOn: Bool, animated: Bool) {
        guard isOn != self.isOn else { return }
        self.isOn = isOn
        layOut(animated: animated)
        needsDisplay = true
    }

    override func updateLayer() {
        CATransaction.begin()
        CATransaction.setAnimationDuration(0.15)
        effectiveAppearance.performAsCurrentDrawingAppearance {
            let off = NSColor.labelColor.withAlphaComponent(0.2)
            track.backgroundColor = (isOn ? Look.accent : off).cgColor
            track.borderColor = NSColor.labelColor.cgColor
            track.borderWidth = options.increasesContrast ? 1 : 0
        }
        CATransaction.commit()
    }

    private func layOut(animated: Bool) {
        let height = Self.size.height - 2 * Self.gap
        // Leans towards where it is about to go.
        let width = isPressed ? height + 4 : height
        let left = isOn ? Self.size.width - Self.gap - width : Self.gap
        let old = knob.presentation() ?? knob
        let (position, oldBounds) = (old.position, old.bounds)
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        knob.frame = CGRect(x: left, y: Self.gap, width: width, height: height)
        knob.cornerRadius = height / 2
        CATransaction.commit()
        guard animated, !options.reducesMotion else { return }
        for (key, from) in [("position", position as Any), ("bounds", oldBounds as Any)] {
            let spring = CASpringAnimation(perceptualDuration: 0.22, bounce: 0)
            spring.keyPath = key
            spring.fromValue = from
            spring.duration = spring.settlingDuration
            knob.add(spring, forKey: key)
        }
    }
}

/// How loud the chicken is. It changes while the user drags.
final class VolumeRow: MenuRow {
    var onChange: (Float) -> Void = { _ in }
    /// The user let go, so it is time to let them hear the new volume.
    var onRelease: () -> Void = {}

    let slider = VolumeSlider(value: 0, minValue: 0, maxValue: 1, target: nil, action: nil)

    override init() {
        super.init()
        slider.target = self
        slider.action = #selector(moved)
        slider.isContinuous = true
        slider.controlSize = .small
        slider.trackFillColor = .secondaryLabelColor
        slider.setAccessibilityLabel("Volume")
        slider.onRelease = { [unowned self] in onRelease() }
        place(slider)
        start(with: slider)
        NSLayoutConstraint.activate([
            slider.trailingAnchor.constraint(
                equalTo: trailingAnchor, constant: -Self.trailingInset),
        ])
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("Not made from a nib") }

    func show(_ volume: Float, isEnabled: Bool) {
        slider.floatValue = volume
        slider.isEnabled = isEnabled
    }

    @objc private func moved() { onChange(slider.floatValue) }

    override fileprivate func adjust(by step: Int) {
        guard slider.isEnabled else { return }
        slider.floatValue += Float(step) * 0.1
        moved()
        onRelease()
    }
}

final class VolumeSlider: NSSlider {
    var onRelease: () -> Void = {}

    /// Follows the mouse until the button is up again. AppKit keeps to that
    /// for a slider with this method of its own, also on macOS 27, where
    /// actions no longer say which event they came from.
    override func mouseDown(with event: NSEvent) {
        guard isEnabled else { return }
        super.mouseDown(with: event)
        onRelease()
    }
}

/// Small, medium or large.
final class SizeRow: MenuRow {
    private let choice: NSSegmentedControl
    private let onPick: (Size) -> Void

    init(onPick: @escaping (Size) -> Void) {
        self.onPick = onPick
        choice = NSSegmentedControl(
            labels: Size.allCases.map(\.letter), trackingMode: .selectOne, target: nil, action: nil)
        super.init()
        choice.target = self
        choice.action = #selector(picked)
        choice.controlSize = .small
        for (index, size) in Size.allCases.enumerated() {
            choice.setWidth(30, forSegment: index)
            choice.setToolTip(size.title, forSegment: index)
        }
        choice.setAccessibilityLabel("Size")
        add("Size", choice)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("Not made from a nib") }

    var chosen: Size? {
        Size.allCases.indices.contains(choice.selectedSegment)
            ? Size.allCases[choice.selectedSegment] : nil
    }

    func show(_ size: Size) {
        choice.selectedSegment = Size.allCases.firstIndex(of: size) ?? -1
    }

    func pick(_ size: Size) {
        show(size)
        onPick(size)
    }

    @objc private func picked() { chosen.map(onPick) }

    override fileprivate func adjust(by step: Int) {
        let index = choice.selectedSegment + step
        if Size.allCases.indices.contains(index) { pick(Size.allCases[index]) }
    }
}

extension Size {
    var letter: String {
        switch self {
        case .small: "S"
        case .medium: "M"
        case .large: "L"
        }
    }

    var title: String {
        switch self {
        case .small: "Small"
        case .medium: "Medium"
        case .large: "Large"
        }
    }
}
