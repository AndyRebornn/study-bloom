import AppKit
import Foundation

let root = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
let svg = root.appendingPathComponent("assets/study-bloom.svg")
guard let source = NSImage(contentsOf: svg) else { fatalError("Cannot read brand SVG") }

func render(_ size: Int, to destination: URL, scale: CGFloat = 1) throws {
    guard let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: size, pixelsHigh: size,
        bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
        colorSpaceName: .deviceRGB, bytesPerRow: size * 4, bitsPerPixel: 32),
        let context = NSGraphicsContext(bitmapImageRep: bitmap) else { fatalError("Cannot create bitmap") }
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = context
    context.cgContext.clear(CGRect(x: 0, y: 0, width: size, height: size))
    context.imageInterpolation = .high
    let dimension = CGFloat(size) * scale
    let inset = (CGFloat(size) - dimension) / 2
    source.draw(in: NSRect(x: inset, y: inset, width: dimension, height: dimension), from: .zero,
        operation: .sourceOver, fraction: 1, respectFlipped: true, hints: nil)
    NSGraphicsContext.restoreGraphicsState()
    guard let png = bitmap.representation(using: .png, properties: [:]) else { fatalError("Cannot encode PNG") }
    try FileManager.default.createDirectory(at: destination.deletingLastPathComponent(), withIntermediateDirectories: true)
    try png.write(to: destination)
}

for size in [1024, 256, 128] {
    let name = size == 1024 ? "study-bloom.png" : "study-bloom-\(size).png"
    try render(size, to: root.appendingPathComponent("assets/" + name))
}
for (size, name) in [(50, "StoreLogo.png"), (44, "Square44x44Logo.png"),
                     (150, "Square150x150Logo.png"), (88, "Square44x44Logo.scale-200.png"),
                     (300, "Square150x150Logo.scale-200.png")] {
    try render(size, to: root.appendingPathComponent("store/Assets/" + name))
}

// macOS Dock icons use a transparent margin around the artwork.
let iconset = FileManager.default.temporaryDirectory
    .appendingPathComponent("StudyBloom-\(UUID().uuidString).iconset", isDirectory: true)
try FileManager.default.createDirectory(at: iconset, withIntermediateDirectories: true)
defer { try? FileManager.default.removeItem(at: iconset) }
for size in [16, 32, 128, 256, 512] {
    try render(size, to: iconset.appendingPathComponent("icon_\(size)x\(size).png"), scale: 0.82)
    try render(size * 2, to: iconset.appendingPathComponent("icon_\(size)x\(size)@2x.png"), scale: 0.82)
}
let iconutil = Process()
iconutil.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
iconutil.arguments = ["-c", "icns", iconset.path, "-o", root.appendingPathComponent("assets/study-bloom.icns").path]
try iconutil.run()
iconutil.waitUntilExit()
guard iconutil.terminationStatus == 0 else { fatalError("Cannot create macOS icon") }
