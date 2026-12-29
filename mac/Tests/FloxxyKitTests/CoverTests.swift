import CoreGraphics
import Testing

@testable import FloxxyKit

/// Which window the chicken has to stay behind.
struct CoverTests {
    private let picker = CGRect(x: 0, y: 0, width: 400, height: 500)
    private let about = CGRect(x: 380, y: 0, width: 300, height: 500)

    private func window(
        _ number: Int, _ frame: CGRect, under others: [CGRect] = []
    ) -> Cover.Window {
        Cover.Window(number: number, frame: frame) { others }
    }

    @Test func `the farther of two windows is the one to go behind`() {
        // One bird over each window, and they touch each other.
        let pair = [
            CGRect(x: 300, y: 100, width: 75, height: 80),
            CGRect(x: 370, y: 100, width: 80, height: 80),
        ]
        let (one, two) = (window(1, picker), window(2, about))
        #expect(Cover.window(for: pair, among: [one, two]) == 2)
        #expect(Cover.window(for: pair, among: [two, one]) == 1)
        #expect(Cover.window(for: pair, among: [one]) == 1)
        #expect(Cover.window(for: pair, among: [two]) == 2)
        #expect(Cover.window(for: pair, among: []) == nil)
        #expect(Cover.window(for: [pair[0]], among: [one, two]) == 1)
    }

    @Test func `a window counts while any of it shows under the chicken`() {
        let place = [CGRect(x: 100, y: 100, width: 100, height: 100)]
        func answer(under others: CGRect...) -> Int? {
            Cover.window(for: place, among: [window(1, picker, under: others)])
        }
        // All but a strip at the edge.
        #expect(answer(under: CGRect(x: 0, y: 0, width: 190, height: 500)) == 1)
        #expect(answer(under: CGRect(x: 0, y: 110, width: 500, height: 500)) == 1)
        // All but a hole in the middle, by four windows around it.
        #expect(
            answer(
                under: CGRect(x: 0, y: 0, width: 140, height: 500),
                CGRect(x: 160, y: 0, width: 300, height: 500),
                CGRect(x: 0, y: 0, width: 400, height: 140),
                CGRect(x: 0, y: 160, width: 400, height: 300)) == 1)
        #expect(answer(under: picker) == nil)
        #expect(
            answer(
                under: CGRect(x: 0, y: 0, width: 150, height: 500),
                CGRect(x: 150, y: 0, width: 300, height: 500)) == nil)
        #expect(Cover.window(for: [CGRect(x: 900, y: 0, width: 9, height: 9)], among: [window(1, picker)]) == nil)
    }
}
