// art.png (made with Google Flow) -> the icons of both systems:
//   swift app/icon/make_icon.swift     in the root of the repository
// macOS: the artwork in the rounded square of Apple's icon grid, 824 of 1024 points, with its shadow.
// Windows: the same shape up to the edges.
import AppKit

let folder = "app/icon"
guard let art = NSImage(contentsOfFile: "\(folder)/art.png") else { fatalError("app/icon/art.png") }

func icon(_ size: Int, margin: CGFloat, shadow: Bool) -> Data {
    let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: size, pixelsHigh: size, bitsPerSample: 8, samplesPerPixel: 4,
                               hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    NSGraphicsContext.current!.imageInterpolation = .high
    let side = CGFloat(size), unit = side / 1024
    let box = NSRect(x: 0, y: 0, width: side, height: side).insetBy(dx: margin * unit, dy: margin * unit)
    let shape = NSBezierPath(roundedRect: box, xRadius: box.width * 0.225, yRadius: box.width * 0.225)
    if shadow {
        NSGraphicsContext.saveGraphicsState()
        let s = NSShadow()
        s.shadowColor = .black.withAlphaComponent(0.3)
        s.shadowOffset = NSSize(width: 0, height: -10 * unit)
        s.shadowBlurRadius = 20 * unit
        s.set()
        NSColor.black.setFill()
        shape.fill()
        NSGraphicsContext.restoreGraphicsState()
    }
    shape.addClip()
    // the symbol a little larger than in the artwork: small sizes need it
    let grow = box.width * (size <= 32 ? 0.17 : 0.06)
    art.draw(in: box.insetBy(dx: -grow, dy: -grow), from: .zero, operation: .sourceOver, fraction: 1)
    NSGraphicsContext.restoreGraphicsState()
    return rep.representation(using: .png, properties: [:])!
}

func run(_ tool: String, _ arguments: [String]) {
    let p = try! Process.run(URL(fileURLWithPath: tool), arguments: arguments)
    p.waitUntilExit()
    precondition(p.terminationStatus == 0, tool)
}

let set = FileManager.default.temporaryDirectory.appendingPathComponent("Bayon-\(getpid()).iconset")
try! FileManager.default.createDirectory(at: set, withIntermediateDirectories: true)
for s in [16, 32, 128, 256, 512] {
    try! icon(s, margin: 100, shadow: true).write(to: set.appendingPathComponent("icon_\(s)x\(s).png"))
    try! icon(s * 2, margin: 100, shadow: true).write(to: set.appendingPathComponent("icon_\(s)x\(s)@2x.png"))
}
run("/usr/bin/iconutil", ["-c", "icns", set.path, "-o", "\(folder)/AppIcon.icns"])
try! FileManager.default.removeItem(at: set)
try! icon(512, margin: 100, shadow: true).write(to: URL(fileURLWithPath: "\(folder)/icon.png"))

// .ico: a directory of PNG files
var head = Data([0, 0, 1, 0]), images = Data()
let sizes = [16, 20, 24, 32, 40, 48, 64, 256]
func le(_ v: Int, _ bytes: Int) -> Data { Data((0..<bytes).map { UInt8(v >> (8 * $0) & 255) }) }
head += le(sizes.count, 2)
for s in sizes {
    let png = icon(s, margin: 0, shadow: false)
    head += Data([UInt8(s & 255), UInt8(s & 255), 0, 0]) + le(1, 2) + le(32, 2) + le(png.count, 4)
    head += le(6 + 16 * sizes.count + images.count, 4)
    images += png
}
try! (head + images).write(to: URL(fileURLWithPath: "\(folder)/bayon.ico"))
