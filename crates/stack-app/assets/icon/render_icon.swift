// Renders the Focus Stacker app icon from Phosphor's STACK glyph, the icon the app
// uses for a focus stack. The lower layers are drawn out of focus and the top one
// sharp, in the app's accent blue, like a stacked result.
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
let glyphHeight: CGFloat = 540

/// `egui_phosphor::regular::STACK`.
let stackCodepoint: UInt16 = 0xE466

let srgb = CGColorSpace(name: CGColorSpace.sRGB)!
let ciContext = CIContext(options: [.workingColorSpace: srgb])

func rgb(_ r: CGFloat, _ g: CGFloat, _ b: CGFloat, _ a: CGFloat = 1) -> CGColor {
    CGColor(colorSpace: srgb, components: [r / 255, g / 255, b / 255, a])!
}

/// `theme::ACCENT`, and a lighter tint of it for the top of the gradient.
let accent = rgb(62, 132, 230)
let accentLight = rgb(120, 178, 250)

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

/// The STACK glyph's layers, scaled and centered on the canvas.
struct StackLayers {
    let bottom: CGPath
    let middle: CGPath
    let topOutline: CGPath
    let topInside: CGPath
}

func stackLayers(_ font: CTFont) -> StackLayers {
    let glyph = glyphPath(font, stackCodepoint)
    let box = glyph.boundingBoxOfPath
    let scale = glyphHeight / box.height
    var transform = CGAffineTransform(translationX: canvas / 2, y: canvas / 2 + 6)
        .scaledBy(x: scale, y: scale)
        .translatedBy(x: -box.midX, y: -box.midY)
    let placed = glyph.copy(using: &transform)!
    // Bottom chevron, middle chevron, then the top diamond's outer and inner edge.
    let parts = contours(of: placed).sorted { $0.boundingBoxOfPath.midY < $1.boundingBoxOfPath.midY }
    precondition(parts.count == 4, "expected 4 contours in STACK, got \(parts.count)")
    let top = parts[2...].sorted { $0.boundingBoxOfPath.width > $1.boundingBoxOfPath.width }
    let outline = CGMutablePath()
    top.forEach { outline.addPath($0) }
    return StackLayers(bottom: parts[0], middle: parts[1], topOutline: outline, topInside: top[1])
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
    layer.fillPath()
    let image = blurred(layer.makeImage()!, sigma: sigma)
    context.draw(image, in: CGRect(x: 0, y: 0, width: canvas, height: canvas))
}

func verticalGradient(_ context: CGContext, in rect: CGRect, top: CGColor, bottom: CGColor) {
    let gradient = CGGradient(colorsSpace: srgb, colors: [bottom, top] as CFArray, locations: [0, 1])!
    context.drawLinearGradient(
        gradient, start: CGPoint(x: 0, y: rect.minY), end: CGPoint(x: 0, y: rect.maxY), options: [])
}

func drawBody(_ context: CGContext) {
    let top = rgb(64, 64, 66)
    let bottom = rgb(24, 24, 26)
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

func drawStack(_ context: CGContext, _ layers: StackLayers) {
    drawSoft(context, layers.bottom, rgb(255, 255, 255, 0.38), sigma: 9)
    drawSoft(context, layers.middle, rgb(255, 255, 255, 0.66), sigma: 4)

    // A soft blue glow under the sharp top layer, then its accent fill and white edge.
    drawSoft(context, layers.topInside, rgb(62, 132, 230, 0.55), sigma: 36)
    context.saveGState()
    context.addPath(layers.topInside)
    context.clip()
    verticalGradient(context, in: layers.topInside.boundingBoxOfPath, top: accentLight, bottom: accent)
    context.restoreGState()

    context.addPath(layers.topOutline)
    context.setFillColor(rgb(250, 250, 250))
    context.fillPath()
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
drawStack(context, stackLayers(font))
writePNG(context.makeImage()!, to: arguments[2])
