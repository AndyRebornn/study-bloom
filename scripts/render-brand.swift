import AppKit
import Foundation

let root = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
let svg = root.appendingPathComponent("assets/study-bloom.svg")
guard let source = NSImage(contentsOf: svg) else { fatalError("Cannot read brand SVG") }

func render(_ size: Int, to destination: URL) throws {
    guard let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: size, pixelsHigh: size,
        bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
        colorSpaceName: .deviceRGB, bytesPerRow: size * 4, bitsPerPixel: 32),
        let context = NSGraphicsContext(bitmapImageRep: bitmap) else { fatalError("Cannot create bitmap") }
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = context
    context.cgContext.clear(CGRect(x: 0, y: 0, width: size, height: size))
    context.imageInterpolation = .high
    source.draw(in: NSRect(x: 0, y: 0, width: size, height: size), from: .zero,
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
