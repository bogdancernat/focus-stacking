// Renders the Focaccia app icon from the front slice of Phosphor's BREAD glyph.
// Three slices stand one behind the other like a focus stack: the back two out of
// focus, the front one sharp, with a crust in the app's gold accent.
//
// Regenerate (run from this folder; needs only the Xcode command line tools):
//
//   swift render_icon.swift ~/.cargo/registry/src/*/egui-phosphor-0.14.0/res/Phosphor.ttf icon-1024.png
//   sips -Z 512 icon-1024.png --out app-icon.png
//   mkdir AppIcon.iconset
//   for s in 16 32 128 256 512; do
//     sips -Z $s icon-1024.png --out AppIcon.iconset/icon_${s}x${s}.png
//     sips -Z $((s * 2)) icon-1024.png --out AppIcon.iconset/icon_${s}x${s}@2x.png
//   done
//   iconutil -c icns AppIcon.iconset && rm -r AppIcon.iconset icon-1024.png

import CoreGraphics
import CoreImage
import CoreText
import Foundation
import ImageIO
import UniformTypeIdentifiers

let canvas: CGFloat = 1024
// Apple's macOS icon grid: an 824 px body, with a 100 px margin for its shadow.
let bodyRect = CGRect(x: 100, y: 100, width: 824, height: 824)
let bodyCornerRadius: CGFloat = 185
let sliceHeight: CGFloat = 430
// Each slice further back sits this far up and to the right of the one before it.
let sliceStep = CGVector(dx: 62, dy: 50)
let crustWidth: CGFloat = 30

/// `egui_phosphor::regular::BREAD`.
let breadCodepoint: UInt16 = 0xE81C

let srgb = CGColorSpace(name: CGColorSpace.sRGB)!
let ciContext = CIContext(options: [.workingColorSpace: srgb])

func rgb(_ r: CGFloat, _ g: CGFloat, _ b: CGFloat, _ a: CGFloat = 1) -> CGColor {
    CGColor(colorSpace: srgb, components: [r / 255, g / 255, b / 255, a])!
}

/// The dark theme's accent, and a lighter tint of it for the top of the crust.
let crust = rgb(222, 158, 62)
let crustLight = rgb(244, 196, 110)
/// The soft inside of a slice, lighter at the top where the light falls.
let crumb = rgb(250, 230, 188)
let crumbLight = rgb(255, 246, 222)
let crumbHole = rgb(232, 204, 150)

func makeContext() -> CGContext {
    CGContext(
        data: nil, width: Int(canvas), height: Int(canvas), bitsPerComponent: 8,
        bytesPerRow: 0, space: srgb,
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
}

func loadFont(_ path: String) -> CTFont {
    let url = URL(fileURLWithPath: path) as CFURL
    guard let descriptors = CTFontManagerCreateFontDescriptorsFromURL(url) as? [CTFontDescriptor],
        let descriptor = descriptors.first
    else { fatalError("no font in \(path)") }
    return CTFontCreateWithFontDescriptor(descriptor, 256, nil)
}

func glyphPath(_ font: CTFont, _ codepoint: UInt16) -> CGPath {
    var chars: [UniChar] = [codepoint]
    var glyphs: [CGGlyph] = [0]
    guard CTFontGetGlyphsForCharacters(font, &chars, &glyphs, 1),
        let path = CTFontCreatePathForGlyph(font, glyphs[0], nil)
    else { fatalError("no glyph for U+\(String(codepoint, radix: 16))") }
    return path
}

/// Splits a glyph outline into its contours, one path per `moveTo`.
func contours(of path: CGPath) -> [CGMutablePath] {
    var result: [CGMutablePath] = []
    path.applyWithBlock { pointer in
        let element = pointer.pointee
        let p = element.points
        switch element.type {
        case .moveToPoint:
            let contour = CGMutablePath()
            contour.move(to: p[0])
            result.append(contour)
        case .addLineToPoint: result.last?.addLine(to: p[0])
        case .addQuadCurveToPoint: result.last?.addQuadCurve(to: p[1], control: p[0])
        case .addCurveToPoint: result.last?.addCurve(to: p[2], control1: p[0], control2: p[1])
        case .closeSubpath: result.last?.closeSubpath()
        @unknown default: break
        }
    }
    return result
}

/// The front slice's inner edge from the BREAD glyph, scaled to `sliceHeight`, with the
/// whole stack of slices centered on the canvas. The first slice is the front one.
func slices(_ font: CTFont) -> [CGPath] {
    // The loaf's outline, the front slice's inner edge, and the back slice's inner edge.
    let parts = contours(of: glyphPath(font, breadCodepoint))
        .sorted { $0.boundingBoxOfPath.width > $1.boundingBoxOfPath.width }
    precondition(parts.count == 3, "expected 3 contours in BREAD, got \(parts.count)")
    let slice = parts[1]
    let box = slice.boundingBoxOfPath
    let scale = sliceHeight / box.height
    let stackWidth = box.width * scale + 2 * sliceStep.dx
    let stackHeight = sliceHeight + 2 * sliceStep.dy
    let frontCenter = CGPoint(
        x: canvas / 2 - stackWidth / 2 + box.width * scale / 2,
        y: canvas / 2 - stackHeight / 2 + sliceHeight / 2 - 8)
    return (0..<3).map { depth in
        var transform = CGAffineTransform(
            translationX: frontCenter.x + CGFloat(depth) * sliceStep.dx,
            y: frontCenter.y + CGFloat(depth) * sliceStep.dy
        )
        .scaledBy(x: scale, y: scale)
        .translatedBy(x: -box.midX, y: -box.midY)
        return slice.copy(using: &transform)!
    }
}

/// A slice's whole shape: its inner edge grown outward by the crust.
func silhouette(_ slice: CGPath) -> CGPath {
    let crustRing = slice.copy(
        strokingWithWidth: crustWidth * 2, lineCap: .round, lineJoin: .round, miterLimit: 10)
    let shape = CGMutablePath()
    shape.addPath(slice)
    shape.addPath(crustRing)
    return shape
}

func blurred(_ image: CGImage, sigma: CGFloat) -> CGImage {
    let input = CIImage(cgImage: image)
    let output = input.clampedToExtent().applyingGaussianBlur(sigma: sigma).cropped(to: input.extent)
    return ciContext.createCGImage(output, from: input.extent)!
}

/// Fills `path` on its own layer, blurs it, and draws it onto `context`.
func drawSoft(_ context: CGContext, _ path: CGPath, _ color: CGColor, sigma: CGFloat) {
    let layer = makeContext()
    layer.addPath(path)
    layer.setFillColor(color)
    layer.fillPath(using: .winding)
    let image = blurred(layer.makeImage()!, sigma: sigma)
    context.draw(image, in: CGRect(x: 0, y: 0, width: canvas, height: canvas))
}

func verticalGradient(_ context: CGContext, in rect: CGRect, top: CGColor, bottom: CGColor) {
    let gradient = CGGradient(colorsSpace: srgb, colors: [bottom, top] as CFArray, locations: [0, 1])!
    context.drawLinearGradient(
        gradient, start: CGPoint(x: 0, y: rect.minY), end: CGPoint(x: 0, y: rect.maxY), options: [])
}

func drawBody(_ context: CGContext) {
    let top = rgb(64, 60, 56)
    let bottom = rgb(26, 24, 22)
    let body = CGPath(
        roundedRect: bodyRect, cornerWidth: bodyCornerRadius, cornerHeight: bodyCornerRadius,
        transform: nil)
    context.saveGState()
    context.setShadow(offset: CGSize(width: 0, height: -10), blur: 22, color: rgb(0, 0, 0, 0.35))
    context.addPath(body)
    context.setFillColor(bottom)
    context.fillPath()
    context.restoreGState()

    context.saveGState()
    context.addPath(body)
    context.clip()
    verticalGradient(context, in: bodyRect, top: top, bottom: bottom)
    context.restoreGState()

    // A faint light edge, like the hairline on the app's glass panels.
    let inset = bodyRect.insetBy(dx: 1.5, dy: 1.5)
    context.addPath(
        CGPath(
            roundedRect: inset, cornerWidth: bodyCornerRadius - 1.5,
            cornerHeight: bodyCornerRadius - 1.5, transform: nil))
    context.setStrokeColor(rgb(255, 255, 255, 0.10))
    context.setLineWidth(3)
    context.strokePath()
}

/// A few air holes in the crumb, placed relative to the slice's box, as fractions of it.
func drawHoles(_ context: CGContext, in box: CGRect) {
    let holes: [(x: CGFloat, y: CGFloat, size: CGFloat)] = [
        (0.30, 0.55, 0.075), (0.62, 0.40, 0.06), (0.45, 0.22, 0.05), (0.70, 0.68, 0.045),
        (0.22, 0.30, 0.04),
    ]
    context.setFillColor(crumbHole)
    for hole in holes {
        let size = box.width * hole.size
        let center = CGPoint(x: box.minX + box.width * hole.x, y: box.minY + box.height * hole.y)
        context.fillEllipse(
            in: CGRect(x: center.x - size / 2, y: center.y - size * 0.4, width: size, height: size * 0.8))
    }
}

func drawSlices(_ context: CGContext, _ slices: [CGPath]) {
    let front = slices[0]
    // The back slices first, furthest and blurriest first, like the out-of-focus frames.
    drawSoft(context, silhouette(slices[2]), rgb(222, 158, 62, 0.40), sigma: 10)
    drawSoft(context, silhouette(slices[1]), rgb(222, 158, 62, 0.70), sigma: 5)

    // A soft gold glow under the sharp front slice.
    drawSoft(context, silhouette(front), rgb(222, 158, 62, 0.45), sigma: 34)

    let frontShape = silhouette(front)
    context.saveGState()
    context.addPath(frontShape)
    context.clip(using: .winding)
    verticalGradient(context, in: frontShape.boundingBoxOfPath, top: crustLight, bottom: crust)
    context.restoreGState()

    context.saveGState()
    context.addPath(front)
    context.clip()
    let box = front.boundingBoxOfPath
    verticalGradient(context, in: box, top: crumbLight, bottom: crumb)
    drawHoles(context, in: box)
    context.restoreGState()
}

func writePNG(_ image: CGImage, to path: String) {
    let url = URL(fileURLWithPath: path) as CFURL
    guard let destination = CGImageDestinationCreateWithURL(url, UTType.png.identifier as CFString, 1, nil)
    else { fatalError("cannot write \(path)") }
    CGImageDestinationAddImage(destination, image, nil)
    guard CGImageDestinationFinalize(destination) else { fatalError("cannot write \(path)") }
}

let arguments = CommandLine.arguments
guard arguments.count == 3 else { fatalError("usage: render_icon.swift <Phosphor.ttf> <out.png>") }
let font = loadFont(arguments[1])
let context = makeContext()
drawBody(context)
drawSlices(context, slices(font))
writePNG(context.makeImage()!, to: arguments[2])
