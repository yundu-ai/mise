#!/usr/bin/env swift
// Renders a crisp 2x Retina (1320x880 px for a 660x440 pt Finder window) macOS DMG
// installer background inspired by prettydmg.com in Mise's soft-glass warm-stone palette.

import AppKit
import CoreGraphics
import Foundation

guard CommandLine.arguments.count >= 2 else {
    fputs("Usage: swift render-dmg-bg.swift <output-png-path>\n", stderr)
    exit(2)
}

let outputPath = CommandLine.arguments[1]
let width: CGFloat = 1320
let height: CGFloat = 880

guard let rep = NSBitmapImageRep(
    bitmapDataPlanes: nil,
    pixelsWide: Int(width),
    pixelsHigh: Int(height),
    bitsPerSample: 8,
    samplesPerPixel: 4,
    hasAlpha: true,
    isPlanar: false,
    colorSpaceName: .deviceRGB,
    bytesPerRow: 0,
    bitsPerPixel: 0
) else {
    fputs("Failed to allocate bitmap rep\n", stderr)
    exit(1)
}

NSGraphicsContext.saveGraphicsState()
guard let nsCtx = NSGraphicsContext(bitmapImageRep: rep) else {
    fputs("Failed to create graphics context\n", stderr)
    exit(1)
}
NSGraphicsContext.current = nsCtx
let ctx = nsCtx.cgContext
let colorSpace = CGColorSpaceCreateDeviceRGB()

// 1. Soft warm-stone vertical base gradient (#F6F4EF -> #ECEAE3)
let bgColors = [
    CGColor(colorSpace: colorSpace, components: [0.965, 0.957, 0.937, 1.0])!,
    CGColor(colorSpace: colorSpace, components: [0.922, 0.914, 0.890, 1.0])!,
] as CFArray
if let bgGrad = CGGradient(colorsSpace: colorSpace, colors: bgColors, locations: [0.0, 1.0]) {
    ctx.drawLinearGradient(
        bgGrad,
        start: CGPoint(x: 0, y: height),
        end: CGPoint(x: 0, y: 0),
        options: []
    )
}

// 2. Subtle terracotta ambient glow behind the center transfer path
let glowColors = [
    CGColor(colorSpace: colorSpace, components: [0.831, 0.322, 0.180, 0.10])!,
    CGColor(colorSpace: colorSpace, components: [0.831, 0.322, 0.180, 0.00])!,
] as CFArray
if let glow = CGGradient(colorsSpace: colorSpace, colors: glowColors, locations: [0.0, 1.0]) {
    ctx.drawRadialGradient(
        glow,
        startCenter: CGPoint(x: width * 0.5, y: height * 0.50),
        startRadius: 0,
        endCenter: CGPoint(x: width * 0.5, y: height * 0.50),
        endRadius: 460,
        options: []
    )
}

// 3. Soft glass icon landing pads aligned with Finder coordinates:
//    App icon at (180, 225) pt -> (360, 430) px in CoreGraphics bottom-up space
//    Applications at (480, 225) pt -> (960, 430) px
func drawGlassPad(center: CGPoint, size: CGFloat) {
    let rect = CGRect(x: center.x - size / 2, y: center.y - size / 2, width: size, height: size)
    let path = CGPath(roundedRect: rect, cornerWidth: 56, cornerHeight: 56, transform: nil)
    ctx.saveGState()
    ctx.setShadow(
        offset: CGSize(width: 0, height: -10),
        blur: 32,
        color: CGColor(colorSpace: colorSpace, components: [0.094, 0.090, 0.082, 0.08])!
    )
    ctx.addPath(path)
    ctx.setFillColor(CGColor(colorSpace: colorSpace, components: [1.0, 1.0, 1.0, 0.68])!)
    ctx.fillPath()
    ctx.restoreGState()

    ctx.addPath(path)
    ctx.setStrokeColor(CGColor(colorSpace: colorSpace, components: [1.0, 1.0, 1.0, 0.90])!)
    ctx.setLineWidth(2.0)
    ctx.strokePath()
}

drawGlassPad(center: CGPoint(x: 360, y: 430), size: 320)
drawGlassPad(center: CGPoint(x: 960, y: 430), size: 320)

// 4. Minimalist terracotta transfer arrow between the two pads
ctx.saveGState()
ctx.setStrokeColor(CGColor(colorSpace: colorSpace, components: [0.831, 0.322, 0.180, 0.88])!)
ctx.setLineWidth(6.0)
ctx.setLineCap(.round)
ctx.setLineJoin(.round)
ctx.setLineDash(phase: 0, lengths: [12, 12])
ctx.move(to: CGPoint(x: 565, y: 430))
ctx.addLine(to: CGPoint(x: 738, y: 430))
ctx.strokePath()

ctx.setLineDash(phase: 0, lengths: [])
ctx.move(to: CGPoint(x: 716, y: 454))
ctx.addLine(to: CGPoint(x: 744, y: 430))
ctx.addLine(to: CGPoint(x: 716, y: 406))
ctx.strokePath()
ctx.restoreGState()

// 5. Crisp editorial header & subtle footer hint
let titleStyle = NSMutableParagraphStyle()
titleStyle.alignment = .center

let titleAttrs: [NSAttributedString.Key: Any] = [
    .font: NSFont.systemFont(ofSize: 44, weight: .bold),
    .foregroundColor: NSColor(calibratedRed: 0.094, green: 0.090, blue: 0.082, alpha: 1.0),
    .paragraphStyle: titleStyle,
    .kern: -0.8,
]
NSAttributedString(string: "Install Mise", attributes: titleAttrs)
    .draw(in: CGRect(x: 0, y: height - 146, width: width, height: 64))

let subtitleAttrs: [NSAttributedString.Key: Any] = [
    .font: NSFont.systemFont(ofSize: 24, weight: .medium),
    .foregroundColor: NSColor(calibratedRed: 0.420, green: 0.408, blue: 0.384, alpha: 1.0),
    .paragraphStyle: titleStyle,
]
NSAttributedString(string: "Drag Mise into Applications to get started", attributes: subtitleAttrs)
    .draw(in: CGRect(x: 0, y: 92, width: width, height: 40))

NSGraphicsContext.restoreGraphicsState()

guard let pngData = rep.representation(using: .png, properties: [:]) else {
    fputs("Failed to encode PNG\n", stderr)
    exit(1)
}
try pngData.write(to: URL(fileURLWithPath: outputPath))
print("Rendered DMG background: \(outputPath)")
