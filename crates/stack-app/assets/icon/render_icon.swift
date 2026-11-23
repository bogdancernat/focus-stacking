// Renders the Focaccia app icon: a round focaccia seen from above, cut into the six
// blades of a camera aperture around a dark lens. Dimples, rosemary and salt make it
// bread; the blades make it a camera. The rim is browned to the app's gold accent.
//
// Regenerate (run from this folder; needs only the Xcode command line tools):
//
//   swift render_icon.swift icon-1024.png
//   sips -Z 512 icon-1024.png --out app-icon.png
//   mkdir AppIcon.iconset
//   for s in 16 32 128 256 512; do
//     sips -Z $s icon-1024.png --out AppIcon.iconset/icon_${s}x${s}.png
//     sips -Z $((s * 2)) icon-1024.png --out AppIcon.iconset/icon_${s}x${s}@2x.png
//   done
//   iconutil -c icns AppIcon.iconset && rm -r AppIcon.iconset icon-1024.png

import CoreGraphics
import CoreImage
import Foundation
import ImageIO
import UniformTypeIdentifiers

let canvas: CGFloat = 1024
// Apple's macOS icon grid: an 824 px body, with a 100 px margin for its shadow.
let bodyRect = CGRect(x: 100, y: 100, width: 824, height: 824)
let bodyCornerRadius: CGFloat = 185
let center = CGPoint(x: 512, y: 512)
let loafRadius: CGFloat = 318
/// Distance from the center to the corners of the aperture's hexagonal opening.
let openingRadius: CGFloat = 112
/// Turns the aperture so no blade edge lies flat, as on a real lens.
let apertureTurn: CGFloat = 0.26
let dimpleSize: CGFloat = 46

let srgb = CGColorSpace(name: CGColorSpace.sRGB)!
let ciContext = CIContext(options: [.workingColorSpace: srgb])

func rgb(_ r: CGFloat, _ g: CGFloat, _ b: CGFloat, _ a: CGFloat = 1) -> CGColor {
    CGColor(colorSpace: srgb, components: [r / 255, g / 255, b / 255, a])!
}

/// The golden top, lit from the upper left, and the browned rim in the app's accent.
let crumbLight = rgb(248, 210, 128)
let crustGold = rgb(190, 120, 44)
let rimBrown = rgb(128, 70, 16, 0.85)
let cutBrown = rgb(96, 50, 10, 0.95)
let rosemary = rgb(52, 92, 58)
let rosemaryLight = rgb(128, 170, 112, 0.85)

func makeContext() -> CGContext {
    CGContext(
        data: nil, width: Int(canvas), height: Int(canvas), bitsPerComponent: 8,
        bytesPerRow: 0, space: srgb,
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
}

func blurred(_ image: CGImage, sigma: CGFloat) -> CGImage {
    let input = CIImage(cgImage: image)
    let output = input.clampedToExtent().applyingGaussianBlur(sigma: sigma).cropped(to: input.extent)
    return ciContext.createCGImage(output, from: input.extent)!
}

/// Draws on a layer of its own, blurs it, and composites it, inside `clip` if given.
func drawSoft(_ context: CGContext, sigma: CGFloat, clip: CGPath? = nil, _ draw: (CGContext) -> Void) {
    let layer = makeContext()
    draw(layer)
    let image = blurred(layer.makeImage()!, sigma: sigma)
    context.saveGState()
    if let clip {
        context.addPath(clip)
        context.clip()
    }
    context.draw(image, in: CGRect(x: 0, y: 0, width: canvas, height: canvas))
    context.restoreGState()
}

/// A fixed sequence of pseudo-random numbers, so every render scatters the same way.
struct Scatter {
    var state: UInt64
    mutating func next(_ low: CGFloat, _ high: CGFloat) -> CGFloat {
        state = state &* 6364136223846793005 &+ 1442695040888963407
        return low + (high - low) * CGFloat((state >> 33) % 10000) / 10000
    }
}

func ellipse(_ center: CGPoint, _ width: CGFloat, _ height: CGFloat) -> CGRect {
    CGRect(x: center.x - width / 2, y: center.y - height / 2, width: width, height: height)
}

func point(angle: CGFloat, radius: CGFloat) -> CGPoint {
    CGPoint(x: center.x + cos(angle) * radius, y: center.y + sin(angle) * radius)
}

func radialGradient(_ context: CGContext, at point: CGPoint, radius: CGFloat, inner: CGColor, outer: CGColor) {
    let gradient = CGGradient(colorsSpace: srgb, colors: [inner, outer] as CFArray, locations: [0, 1])!
    context.drawRadialGradient(
        gradient, startCenter: point, startRadius: 0, endCenter: point, endRadius: radius,
        options: [.drawsAfterEndLocation])
}

func drawBody(_ context: CGContext) {
    let body = CGPath(
        roundedRect: bodyRect, cornerWidth: bodyCornerRadius, cornerHeight: bodyCornerRadius,
        transform: nil)
    context.saveGState()
    context.setShadow(offset: CGSize(width: 0, height: -10), blur: 22, color: rgb(0, 0, 0, 0.35))
    context.addPath(body)
    context.setFillColor(rgb(24, 21, 19))
    context.fillPath()
    context.restoreGState()

    context.saveGState()
    context.addPath(body)
    context.clip()
    let gradient = CGGradient(
        colorsSpace: srgb, colors: [rgb(24, 21, 19), rgb(64, 58, 54)] as CFArray, locations: [0, 1])!
    context.drawLinearGradient(
        gradient, start: CGPoint(x: 0, y: bodyRect.minY), end: CGPoint(x: 0, y: bodyRect.maxY),
        options: [])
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

/// The loaf: a drop shadow, the golden top, a browned rim, and oily dimples.
func drawLoaf(_ context: CGContext, _ loaf: CGPath) {
    drawSoft(context, sigma: 20) { layer in
        layer.translateBy(x: 0, y: -18)
        layer.addPath(loaf)
        layer.setFillColor(rgb(0, 0, 0, 0.6))
        layer.fillPath()
    }
    context.saveGState()
    context.addPath(loaf)
    context.clip()
    let light = CGPoint(x: center.x - 76, y: center.y + 90)
    radialGradient(context, at: light, radius: loafRadius * 1.45, inner: crumbLight, outer: crustGold)
    context.restoreGState()
    drawSoft(context, sigma: 14, clip: loaf) { layer in
        layer.addPath(loaf)
        layer.setStrokeColor(rimBrown)
        layer.setLineWidth(52)
        layer.strokePath()
    }

    // Two rings of dimples, one inner and one outer dimple per blade.
    var scatter = Scatter(state: 5)
    let dimples = (0..<12).map { i -> CGPoint in
        let angle = CGFloat(i) * .pi / 6 + scatter.next(-0.12, 0.12)
        let radius = i % 2 == 0 ? scatter.next(230, 250) : scatter.next(175, 195)
        return point(angle: angle, radius: radius)
    }
    drawSoft(context, sigma: 5, clip: loaf) { layer in
        layer.setFillColor(rgb(156, 90, 24, 0.62))
        for dimple in dimples { layer.fillEllipse(in: ellipse(dimple, dimpleSize, dimpleSize * 0.8)) }
    }
    drawSoft(context, sigma: 2.5, clip: loaf) { layer in
        layer.setFillColor(rgb(255, 240, 196, 0.75))
        for dimple in dimples {
            let shine = CGPoint(x: dimple.x + dimpleSize * 0.12, y: dimple.y - dimpleSize * 0.22)
            layer.fillEllipse(in: ellipse(shine, dimpleSize * 0.44, dimpleSize * 0.14))
        }
    }
}

/// The opening's corners, and the cuts between blades: each side of the hexagon,
/// carried on past its corner to the rim, as on a camera aperture.
func aperture() -> (opening: CGPath, cuts: CGPath) {
    let corners = (0..<6).map { point(angle: apertureTurn + CGFloat($0) * .pi / 3, radius: openingRadius) }
    let opening = CGMutablePath()
    opening.addLines(between: corners)
    opening.closeSubpath()
    let cuts = CGMutablePath()
    for (i, corner) in corners.enumerated() {
        let previous = corners[(i + 5) % 6]
        let length = hypot(corner.x - previous.x, corner.y - previous.y)
        let direction = CGPoint(x: (corner.x - previous.x) / length, y: (corner.y - previous.y) / length)
        // Where the line from the corner meets the rim: |corner + s·direction - center| = loafRadius.
        let offset = CGPoint(x: corner.x - center.x, y: corner.y - center.y)
        let along = offset.x * direction.x + offset.y * direction.y
        let distanceSquared = offset.x * offset.x + offset.y * offset.y
        let toRim = -along + (along * along - distanceSquared + loafRadius * loafRadius).squareRoot()
        cuts.move(to: corner)
        cuts.addLine(
            to: CGPoint(x: corner.x + direction.x * (toRim + 20), y: corner.y + direction.y * (toRim + 20)))
    }
    return (opening, cuts)
}

/// The cuts as grooves: dark, with a lit edge beside them. The opening as a dark lens
/// with an amber glint, the color of a coated lens catching warm light.
func drawAperture(_ context: CGContext, _ loaf: CGPath) {
    let (opening, cuts) = aperture()
    drawSoft(context, sigma: 2, clip: loaf) { layer in
        layer.addPath(cuts)
        layer.setStrokeColor(cutBrown)
        layer.setLineWidth(14)
        layer.strokePath()
    }
    drawSoft(context, sigma: 1, clip: loaf) { layer in
        layer.translateBy(x: -3, y: 4)
        layer.addPath(cuts)
        layer.setStrokeColor(rgb(255, 228, 160, 0.55))
        layer.setLineWidth(3)
        layer.strokePath()
    }

    context.saveGState()
    context.addPath(opening)
    context.clip()
    radialGradient(
        context, at: CGPoint(x: center.x - 12, y: center.y + 14), radius: openingRadius,
        inner: rgb(50, 42, 36), outer: rgb(14, 12, 11))
    context.restoreGState()
    drawSoft(context, sigma: 6, clip: opening) { layer in
        layer.addArc(
            center: center, radius: openingRadius * 0.62, startAngle: 1.75, endAngle: 2.95, clockwise: false)
        layer.setStrokeColor(rgb(255, 190, 96, 0.55))
        layer.setLineWidth(12)
        layer.setLineCap(.round)
        layer.strokePath()
    }
    context.setFillColor(rgb(255, 238, 205, 0.8))
    context.fillEllipse(in: ellipse(CGPoint(x: center.x - 38, y: center.y + 44), 16, 16))
    drawSoft(context, sigma: 1.5) { layer in
        layer.addPath(opening)
        layer.setStrokeColor(cutBrown)
        layer.setLineWidth(10)
        layer.strokePath()
    }
}

/// Fills a rosemary needle lying at `base`, pointing along `angle`.
func fillNeedle(_ context: CGContext, base: CGPoint, angle: CGFloat, width: CGFloat, inset: CGFloat) {
    let length: CGFloat = 44
    context.saveGState()
    context.translateBy(x: base.x, y: base.y)
    context.rotate(by: angle)
    context.fillEllipse(in: CGRect(x: inset, y: -width / 2, width: length - inset * 2, height: width))
    context.restoreGState()
}

/// Loose rosemary needles, each with a soft shadow and a light midrib, and flakes of
/// salt, all on the blades.
func drawToppings(_ context: CGContext, _ loaf: CGPath) {
    var scatter = Scatter(state: 21)
    let needles = (0..<9).map { i -> (CGPoint, CGFloat) in
        let base = point(angle: CGFloat(i) * 0.7 + 0.3, radius: scatter.next(160, 270))
        return (base, scatter.next(0, 6.28))
    }
    drawSoft(context, sigma: 3) { layer in
        layer.translateBy(x: 3, y: -4)
        layer.setFillColor(rgb(40, 20, 0, 0.45))
        for (base, angle) in needles { fillNeedle(layer, base: base, angle: angle, width: 9, inset: 0) }
    }
    context.setFillColor(rosemary)
    for (base, angle) in needles { fillNeedle(context, base: base, angle: angle, width: 9, inset: 0) }
    context.setFillColor(rosemaryLight)
    for (base, angle) in needles { fillNeedle(context, base: base, angle: angle, width: 2.7, inset: 5) }

    // Salt only on the outer part of the blades, clear of the lens.
    let blades = CGMutablePath()
    blades.addPath(loaf)
    blades.addPath(CGPath(ellipseIn: ellipse(center, 300, 300), transform: nil))
    context.saveGState()
    context.addPath(blades)
    context.clip(using: .evenOdd)
    context.setFillColor(rgb(255, 252, 244, 0.92))
    var salt = Scatter(state: 13)
    for _ in 0..<26 {
        let flake = CGPoint(
            x: salt.next(center.x - loafRadius, center.x + loafRadius),
            y: salt.next(center.y - loafRadius, center.y + loafRadius))
        let size = salt.next(6, 11)
        context.saveGState()
        context.translateBy(x: flake.x, y: flake.y)
        context.rotate(by: salt.next(0, 3))
        context.fill(CGRect(x: -size / 2, y: -size / 2, width: size, height: size * 0.8))
        context.restoreGState()
    }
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
guard arguments.count == 2 else { fatalError("usage: render_icon.swift <out.png>") }
let context = makeContext()
let loaf = CGPath(ellipseIn: ellipse(center, loafRadius * 2, loafRadius * 2), transform: nil)
drawBody(context)
drawLoaf(context, loaf)
drawAperture(context, loaf)
drawToppings(context, loaf)
writePNG(context.makeImage()!, to: arguments[1])
