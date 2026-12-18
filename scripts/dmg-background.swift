import AppKit

let outDir = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "target/dmg-bg"
let width = 560
let height = 340

for scale in [1, 2] {
    let pw = width * scale
    let ph = height * scale
    let s = CGFloat(scale)
    let bitmap = NSBitmapImageRep(
        bitmapDataPlanes: nil,
        pixelsWide: pw,
        pixelsHigh: ph,
        bitsPerSample: 8,
        samplesPerPixel: 4,
        hasAlpha: true,
        isPlanar: false,
        colorSpaceName: .deviceRGB,
        bytesPerRow: 0,
        bitsPerPixel: 0
    )!
    bitmap.size = NSSize(width: width, height: height)

    NSGraphicsContext.saveGraphicsState()
    let ctx = NSGraphicsContext(bitmapImageRep: bitmap)!
    NSGraphicsContext.current = ctx
    ctx.cgContext.scaleBy(x: s, y: s)

    let w = CGFloat(width)
    let h = CGFloat(height)

    // Clean light background matching Thermal Studio's teal accent palette
    let gradient = NSGradient(
        starting: NSColor(srgbRed: 0.96, green: 0.975, blue: 0.975, alpha: 1),
        ending: NSColor(srgbRed: 0.91, green: 0.94, blue: 0.94, alpha: 1)
    )!
    gradient.draw(in: NSRect(x: 0, y: 0, width: w, height: h), angle: -90)

    // Subtle top accent bar
    NSColor(srgbRed: 0.09, green: 0.15, blue: 0.15, alpha: 1).setFill()
    NSRect(x: 0, y: h - 4, width: w, height: 4).fill()

    // Title
    let title = NSAttributedString(
        string: "Thermal Studio",
        attributes: [
            .font: NSFont.systemFont(ofSize: 18, weight: .semibold),
            .foregroundColor: NSColor(srgbRed: 0.09, green: 0.15, blue: 0.15, alpha: 1),
        ]
    )
    title.draw(at: NSPoint(x: (w - title.size().width) / 2, y: h - 54))

    // Center drag arrow pointing from Thermal Studio.app (left) to Applications (right)
    let arrowY: CGFloat = 178
    let badgeRect = NSRect(x: w / 2 - 26, y: arrowY - 26, width: 52, height: 52)
    NSColor(srgbRed: 0.09, green: 0.15, blue: 0.15, alpha: 0.08).setFill()
    NSBezierPath(ovalIn: badgeRect).fill()

    let arrow = NSBezierPath()
    arrow.lineWidth = 3.5
    arrow.lineCapStyle = .round
    arrow.lineJoinStyle = .round
    arrow.move(to: NSPoint(x: w / 2 - 12, y: arrowY))
    arrow.line(to: NSPoint(x: w / 2 + 12, y: arrowY))
    arrow.move(to: NSPoint(x: w / 2 + 3, y: arrowY + 9))
    arrow.line(to: NSPoint(x: w / 2 + 12, y: arrowY))
    arrow.line(to: NSPoint(x: w / 2 + 3, y: arrowY - 9))
    NSColor(srgbRed: 0.11, green: 0.37, blue: 0.34, alpha: 1).setStroke()
    arrow.stroke()

    // Bottom helper caption
    let caption = NSAttributedString(
        string: "Drag Thermal Studio to Applications",
        attributes: [
            .font: NSFont.systemFont(ofSize: 12.5, weight: .medium),
            .foregroundColor: NSColor(srgbRed: 0.29, green: 0.36, blue: 0.36, alpha: 1),
        ]
    )
    caption.draw(at: NSPoint(x: (w - caption.size().width) / 2, y: 26))

    NSGraphicsContext.restoreGraphicsState()

    let filename = scale == 1 ? "bg.png" : "bg@2x.png"
    let url = URL(fileURLWithPath: outDir).appendingPathComponent(filename)
    try bitmap.representation(using: .png, properties: [:])!.write(to: url)
}
