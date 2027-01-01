// Floxxy portrait and silhouette artwork. See LICENSE-ART.md.
import CoreGraphics
import Foundation
import ImageIO

let root = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
let sRGB = CGColorSpace(name: CGColorSpace.sRGB)!
let sky = 0xadcfdf

func color(_ rgb: Int, alpha: CGFloat = 1) -> CGColor {
  let channels = [rgb >> 16, rgb >> 8 & 255, rgb & 255].map { CGFloat($0) / 255 }
  return CGColor(colorSpace: sRGB, components: channels + [alpha])!
}

// Top-left origin for the artwork, premultiplied RGBA until PNG export.
func canvas(_ size: Int, draw: (CGContext) -> Void) -> CGImage {
  let c = CGContext(
    data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: size * 4,
    space: sRGB, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
  c.translateBy(x: 0, y: CGFloat(size))
  c.scaleBy(x: 1, y: -1)
  c.interpolationQuality = .high
  draw(c)
  return c.makeImage()!
}

func png(_ image: CGImage) -> Data {
  let bytes = NSMutableData()
  let dest = CGImageDestinationCreateWithData(bytes, "public.png" as CFString, 1, nil)!
  CGImageDestinationAddImage(dest, image, nil)
  precondition(CGImageDestinationFinalize(dest))
  return bytes as Data
}

func portrait() -> CGImage {
  let url = root.appendingPathComponent("source/Ruby.png")
  let source = CGImageSourceCreateWithURL(url as CFURL, nil)!
  let layer = CGImageSourceCreateImageAtIndex(source, 0, nil)!
  precondition(layer.width == 1024 && layer.height == 1024)
  return canvas(1024) { c in
    let frame = CGRect(x: 0, y: 0, width: 1024, height: 1024)
    c.setFillColor(color(sky))
    c.fill(frame)
    c.translateBy(x: 0, y: 1024)
    c.scaleBy(x: 1, y: -1)
    c.draw(layer, in: frame)
  }
}

// Small artwork is plotted on a 16-unit grid. Each segment is a quadratic
// control point followed by its endpoint.
func curve(_ x: CGFloat, _ y: CGFloat, _ segments: [(CGFloat, CGFloat, CGFloat, CGFloat)]) -> CGPath
{
  let path = CGMutablePath()
  path.move(to: CGPoint(x: x, y: y))
  for (cx, cy, x, y) in segments {
    path.addQuadCurve(to: CGPoint(x: x, y: y), control: CGPoint(x: cx, y: cy))
  }
  path.closeSubpath()
  return path
}

func oval(_ x: CGFloat, _ y: CGFloat, _ rx: CGFloat, _ ry: CGFloat) -> CGPath {
  CGPath(ellipseIn: CGRect(x: x - rx, y: y - ry, width: 2 * rx, height: 2 * ry), transform: nil)
}

// A free-standing scalloped neck for the mark, a cropped neck for the tile.
let neck = curve(
  4.1, 5,
  [
    (3.6, 8, 1.35, 11.8), (0.25, 14.4, 3.45, 13.9), (4.25, 16.6, 6.75, 14.8),
    (9.55, 16.8, 10.2, 14.35), (11.9, 14.5, 11.3, 12.6), (10.4, 11.4, 11.4, 10),
    (13, 9.5, 12.4, 5.9), (11, 2.8, 7, 3.1), (5, 3.2, 4.1, 5),
  ])
let crop = curve(
  -1, 8.2,
  [
    (1, 7.9, 2.25, 5.6), (3.8, 2.45, 7.7, 2.35), (11, 2.35, 11.6, 5.8),
    (12.2, 7.7, 10.7, 10.3), (9.8, 11.9, 11.9, 17), (7, 18, -1, 17),
  ])
let comb = curve(
  4.05, 4.9,
  [
    (2.55, 0, 5.1, 2.25), (5.5, 2.65, 5.8, 2.85), (5.45, -1.05, 8, 2.3),
    (9, -1.22, 10, 2.8), (12.7, 0.1, 11.5, 5.65), (7.3, 3.1, 4.05, 4.9),
  ])
let beak = curve(
  10.85, 6.05,
  [
    (11, 5.45, 11.9, 5.98), (18.3, 9, 14.4, 9), (12.6, 9.1, 10.88, 9.05),
    (10.5, 7.46, 10.85, 6.05),
  ])

func head(_ c: CGContext, size: Int, silhouette: Int? = nil) {
  let mark = silhouette != nil
  let parts: [(CGPath, Int)] = [
    (mark ? neck : crop, 0xa34a26),
    (comb, 0xd63a2f),
    (oval(mark ? 11.72 : 10.32, 10.05, 1.16, 1.62), 0xd63a2f),
    (oval(9, 8, 2.45, 2.55), 0xc9382e),
    (beak, 0xdda13e),
  ]
  if !mark {
    c.setLineJoin(.round)
    c.setStrokeColor(color(0xf6f6f6))
    c.setLineWidth(size == 16 ? 0.79 : 0.56)
    for (path, _) in parts {
      c.addPath(path)
      c.strokePath()
    }
  }
  for (path, shade) in parts {
    c.setFillColor(color(silhouette ?? shade))
    c.addPath(path)
    c.fillPath()
  }
  let eye = oval(8.57, 7.43, mark ? 1.51 : 1.25, mark ? 1.51 : 1.36)
  if mark { c.setBlendMode(.clear) }
  c.setFillColor(color(0x1d1512))
  c.addPath(eye)
  c.fillPath()
  if !mark && size > 16 {
    let b = eye.boundingBox
    c.setFillColor(color(0xfff8ec))
    c.fillEllipse(
      in: CGRect(
        x: b.midX, y: b.minY + 0.22 * b.height, width: b.width * 0.32, height: b.width * 0.32))
  }
}

func stamp(_ size: Int, ink: Int) -> CGImage {
  canvas(size) { c in
    let side = CGFloat(size)
    c.translateBy(x: 0.02 * side, y: 0.02 * side)
    c.scaleBy(x: side * 0.96 / 16, y: side * 0.96 / 16)
    head(c, size: size, silhouette: ink)
  }
}

func tilePath() -> CGPath {
  let p = CGMutablePath()
  p.move(to: CGPoint(x: 0.5, y: 0))
  var turn = CGAffineTransform.identity
  for _ in 0..<4 {
    p.addLine(to: CGPoint(x: 0.66, y: 0), transform: turn)
    p.addCurve(
      to: CGPoint(x: 0.929, y: 0.071), control1: CGPoint(x: 0.827, y: 0),
      control2: CGPoint(x: 0.878, y: 0.020), transform: turn)
    p.addCurve(
      to: CGPoint(x: 1, y: 0.34), control1: CGPoint(x: 0.980, y: 0.122),
      control2: CGPoint(x: 1, y: 0.173), transform: turn)
    turn = turn.translatedBy(x: 1, y: 0).rotated(by: .pi / 2)
  }
  p.closeSubpath()
  return p
}

let master = portrait()
let tile = tilePath()

func icon(_ size: Int, mac: Bool) -> CGImage {
  let pixels = CGFloat(size)
  let side = size == 16 ? 14 : (pixels * (mac ? 0.824 : 0.92)).rounded()
  let margin = (pixels - side) / 2
  return canvas(size) { c in
    c.translateBy(x: margin, y: margin)
    c.scaleBy(x: side, y: side)
    if mac {
      c.saveGState()
      c.setShadow(
        offset: CGSize(width: 0, height: -side * 0.012), blur: side * 0.026,
        color: color(0, alpha: 0.21))
      c.setFillColor(color(0x808080))
      c.addPath(tile)
      c.fillPath()
      c.restoreGState()
    }
    c.addPath(tile)
    c.clip()
    let bounds = CGRect(x: 0, y: 0, width: 1, height: 1)
    if size <= 32 {
      c.setFillColor(color(sky))
      c.fill(bounds)
      c.scaleBy(x: 1.0 / 16, y: 1.0 / 16)
      head(c, size: size)
    } else {
      c.translateBy(x: 0, y: 1)
      c.scaleBy(x: 1, y: -1)
      c.draw(master, in: bounds)
    }
  }
}

// Write PNG-backed ICOs. The directory stores little-endian offsets and
// encodes the 256 px dimension as zero.
func ico(_ sizes: [Int], draw: (Int) -> CGImage) -> Data {
  var directory = Data()
  func append<T: FixedWidthInteger>(_ value: T) {
    withUnsafeBytes(of: value.littleEndian) { directory.append(contentsOf: $0) }
  }
  append(UInt16(0))
  append(UInt16(1))
  append(UInt16(sizes.count))
  let firstImage = 6 + sizes.count * 16
  var images = Data()
  for size in sizes {
    let bytes = png(draw(size))
    let side = UInt8(size == 256 ? 0 : size)
    directory.append(contentsOf: [side, side, 0, 0])
    append(UInt16(1))
    append(UInt16(32))
    append(UInt32(bytes.count))
    append(UInt32(firstImage + images.count))
    images.append(bytes)
  }
  return directory + images
}

func makeICNS() throws {
  let temp = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
  let set = temp.appendingPathComponent("Floxxy.iconset")
  try FileManager.default.createDirectory(at: set, withIntermediateDirectories: true)
  defer { try? FileManager.default.removeItem(at: temp) }
  for points in [16, 32, 128, 256, 512] {
    for scale in 1...2 {
      let suffix = scale == 1 ? "" : "@2x"
      let name = "icon_\(points)x\(points)\(suffix).png"
      try png(icon(points * scale, mac: true)).write(to: set.appendingPathComponent(name))
    }
  }
  let tool = Process()
  tool.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
  tool.arguments = [
    "-c", "icns", set.path, "-o", root.appendingPathComponent("mac/Floxxy.icns").path,
  ]
  try tool.run()
  tool.waitUntilExit()
  precondition(tool.terminationStatus == 0, "iconutil failed")
}

// Size qualifiers follow Microsoft's App icon and Tiles tables.
// https://learn.microsoft.com/windows/apps/design/iconography/app-icon-construction
func makeStoreIcons() throws {
  let folder = root.appendingPathComponent("windows/Store")
  try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
  for size in [16, 20, 24, 30, 32, 36, 40, 44, 48, 60, 64, 72, 80, 96, 256] {
    try png(icon(size, mac: false)).write(
      to: folder.appendingPathComponent("AppList.targetsize-\(size).png"))
  }
  for scale in [100, 125, 150, 200, 400] {
    func pixels(_ base: Int) -> Int { (base * scale + 50) / 100 }
    for (name, base) in [("StoreLogo", 50), ("AppList", 44)] {
      try png(icon(pixels(base), mac: false)).write(
        to: folder.appendingPathComponent("\(name).scale-\(scale).png"))
    }
    for (name, w, h) in [("SmallTile", 71, 71), ("MedTile", 150, 150),
                         ("WideTile", 310, 150), ("LargeTile", 310, 310)] {
      let width = pixels(w), height = pixels(h)
      let c = CGContext(
        data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width * 4,
        space: sRGB, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
      let side = pixels(44 * h / 71)
      c.draw(icon(side, mac: false), in: CGRect(
        x: (width - side) / 2, y: (height - side) / 2, width: side, height: side))
      try png(c.makeImage()!).write(to: folder.appendingPathComponent("\(name).scale-\(scale).png"))
    }
  }
}

try makeStoreIcons()
if CommandLine.arguments.contains("--store-only") { exit(0) }

for platform in ["mac", "windows"] {
  try FileManager.default.createDirectory(
    at: root.appendingPathComponent(platform), withIntermediateDirectories: true)
}
try png(master).write(to: root.appendingPathComponent("Portrait.png"))
try makeICNS()
for scale in 1...3 {
  let suffix = scale == 1 ? "" : "@\(scale)x"
  try png(stamp(18 * scale, ink: 0)).write(
    to: root.appendingPathComponent("mac/FloxxyTemplate\(suffix).png"))
}
let traySizes = [16, 20, 24, 32, 40, 48, 64]
try ico(traySizes + [256]) { icon($0, mac: false) }.write(
  to: root.appendingPathComponent("windows/Floxxy.ico"))
for (theme, ink) in [("Light", 0x000000), ("Dark", 0xffffff)] {
  try ico(traySizes) { stamp($0, ink: ink) }.write(
    to: root.appendingPathComponent("windows/Tray\(theme).ico"))
}
