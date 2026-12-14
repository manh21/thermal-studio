import AppKit
for size in [16,32,128,256,512] {
    for scale in [1,2] {
        let n = size*scale
        let d = CGFloat(n)
        let bitmap = NSBitmapImageRep(bitmapDataPlanes:nil, pixelsWide:n, pixelsHigh:n, bitsPerSample:8, samplesPerPixel:4, hasAlpha:true, isPlanar:false, colorSpaceName:.deviceRGB, bytesPerRow:0,bitsPerPixel:0)!
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep:bitmap)
        NSColor(srgbRed:0.09,green:0.15,blue:0.15,alpha:1).setFill()
        NSBezierPath(roundedRect:NSRect(x:d*0.06,y:d*0.06,width:d*0.88,height:d*0.88),xRadius:d*0.2,yRadius:d*0.2).fill()
        let title = NSAttributedString(string:"TS", attributes:[.font:NSFont.systemFont(ofSize:d*0.43,weight:.bold),.foregroundColor:NSColor(srgbRed:0.54,green:0.95,blue:0.78,alpha:1)])
        title.draw(at:NSPoint(x:(d-title.size().width)/2,y:(d-title.size().height)/2))
        NSGraphicsContext.restoreGraphicsState()
        let suffix = scale == 1 ? "" : "@2x"
        try bitmap.representation(using:.png,properties:[:])!.write(to:URL(fileURLWithPath:"target/AppIcon.iconset/icon_\(size)x\(size)\(suffix).png"))
    }
}
