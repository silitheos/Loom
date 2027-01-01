#if os(macOS) && !LOOM_PORTABLE
import AppKit
import XCTest
import LoomApp
import LoomCompiler
@_spi(LoomTools) @_spi(LoomDesktop) @testable import LoomCore
@_spi(LoomTools) @_spi(LoomDesktop) @testable import LoomUI
@_spi(LoomDesktop) @_spi(LoomTools) @testable import LoomTools

final class VMacParityDumpTests: XCTestCase {
    private var printed = 0

    private func emit(_ line: String) { print("VMD " + line); fflush(stdout) }

    private func spin(_ seconds: Double) { RunLoop.current.run(until: Date(timeIntervalSinceNow: seconds)) }

    private func image(_ app: LoomApplicationPage) throws -> CGImage {
        app.platformView.updateNow()
        app.view?.waitForBackgroundWork()
        app.view?.rustPage?.prepareSnapshot()
        return try XCTUnwrap(LoomLayerSnapshot.image(of: try XCTUnwrap(app.platformView.layer), native: (2, LoomRasterSpace.sRGB)))
    }

    private func bytes(_ image: CGImage) -> [UInt8] {
        var out = [UInt8](repeating: 0, count: image.width * image.height * 4)
        out.withUnsafeMutableBytes { raw in
            let c = CGContext(data: raw.baseAddress, width: image.width, height: image.height, bitsPerComponent: 8, bytesPerRow: image.width * 4,
                              space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
            c.draw(image, in: CGRect(x: 0, y: 0, width: image.width, height: image.height))
        }
        return out
    }

    private func sheet(_ a: CGImage, _ b: CGImage, _ mark: CGRect, dark: Bool) -> Data? {
        let w = a.width, h = a.height, gap = 16
        guard let c = CGContext(data: nil, width: w * 2 + gap, height: h, bitsPerComponent: 8, bytesPerRow: 0,
                                space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
        c.setFillColor(CGColor(gray: dark ? 0.1 : 0.95, alpha: 1))
        c.fill(CGRect(x: 0, y: 0, width: w * 2 + gap, height: h))
        c.draw(a, in: CGRect(x: 0, y: 0, width: w, height: h))
        c.draw(b, in: CGRect(x: w + gap, y: 0, width: w, height: h))
        c.setFillColor(CGColor(red: 1, green: 0, blue: 0, alpha: 1))
        c.fill(CGRect(x: w + 5, y: 0, width: 6, height: h))
        guard let out = c.makeImage() else { return nil }
        return NSBitmapImageRep(cgImage: out).representation(using: .png, properties: [:])
    }

    func testDumpBothMacViews() throws {
        _ = NSApplication.shared
        let root = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().appendingPathComponent("Parity")
        let profile = try LoomHostProfileFile.load(root.appendingPathComponent("profile"))
        let tools = LoomDeveloperTools(root: nil, profile: profile)
        let pages = root.appendingPathComponent("pages")
        let strings = LoomPortableCheck.loadStrings(pages.appendingPathComponent("Telegram-Mac/en.lproj/Localizable.strings"))
        let list = try String(contentsOf: root.appendingPathComponent("list.txt"), encoding: .utf8).split(separator: "\n")
        let only = ProcessInfo.processInfo.environment["VMD_ONLY"]
        for row in list {
            let parts = row.split(separator: " ").map(String.init)
            let id = parts[0]
            if let only, !id.hasPrefix(only) { continue }
            let file = pages.appendingPathComponent(parts[1])
            let document: Document
            let registry: LoomLibraries
            var named: [(String, LoomScenario)] = []
            do {
                registry = try tools.fixtureRegistry(for: file)
                document = try tools.compile(file, registry: registry)
                if let all = try LoomScenarios.loadIfPresent(beside: file) {
                    named = try all.previewSettings.keys.sorted().map { ($0, try all.resolve($0)) }
                }
                if named.isEmpty { named = [("none", LoomScenario())] }
            } catch {
                emit("FAIL \(id) \(String(describing: error).prefix(300))")
                continue
            }
            var direct = LoomPlatformContext()
            direct.directPage = nil
            if !document.supportsDirectMacPage { emit("OLDONLY \(id)"); continue }
            for (name, scenario) in named.prefix(8) {
                for dark in [false, true] {
                    do {
                        var images: [CGImage] = []
                        for original in [true, false] {
                            var theme = dark ? LoomTheme.dark : LoomTheme.light
                            if let table = profile.iconTable, let icons = try? LoomIconSet(bytes: Array(table)) { theme.icons = icons }
                            var context = LoomUIContext(theme: theme, localize: { scenario.strings[$0]?.asString ?? strings[$0] ?? $0 })
                            context.platform.directPage = original ? "off" : nil
                            let test = try LoomTestState(scenario, for: document, registry: registry)
                            context.libraries = test.libraries(registry, for: document)
                            let frame = CGRect(origin: .zero, size: test.size(for: document))
                            let app = LoomApplicationPage(id: id, document: document, context: context, initialState: scenario.state, frame: frame, trust: .app)
                            defer { app.page?.close() }
                            XCTAssertEqual(app.platformView is LoomMacPageView, !original)
                            let window = NSWindow(contentRect: frame, styleMask: .borderless, backing: .buffered, defer: true)
                            window.isReleasedWhenClosed = false
                            window.appearance = NSAppearance(named: dark ? .darkAqua : .aqua)
                            window.contentView = app.platformView
                            defer { window.contentView = nil }
                            app.startSources()
                            for _ in 0..<4 {
                                try test.mocks.advance(0, settle: { self.spin(0.05); app.platformView.updateNow() })
                                spin(0.25)
                                app.platformView.updateNow()
                            }
                            spin(0.8)
                            images.append(try image(app))
                        }
                        let a = bytes(images[0]), b = bytes(images[1])
                        let label = "\(id) \(name) \(dark ? "dark" : "light")"
                        let blank = !stride(from: 0, to: a.count, by: 4).contains { a[$0..<$0+4] != a[0..<4] }
                        if images[0].width != images[1].width || images[0].height != images[1].height {
                            emit("SIZE \(label) old \(images[0].width)x\(images[0].height) direct \(images[1].width)x\(images[1].height)")
                            continue
                        }
                        var count = 0, big = 0, x0 = Int.max, y0 = Int.max, x1 = 0, y1 = 0
                        let w = images[0].width
                        for i in stride(from: 0, to: a.count, by: 4) {
                            var d = 0
                            for k in 0..<4 { d = max(d, abs(Int(a[i + k]) - Int(b[i + k]))) }
                            if d == 0 { continue }
                            count += 1
                            if d > 8 { big += 1 }
                            let p = i / 4
                            x0 = min(x0, p % w); x1 = max(x1, p % w); y0 = min(y0, p / w); y1 = max(y1, p / w)
                        }
                        if count == 0 { emit("SAME \(label) \(w)x\(images[0].height)\(blank ? " BLANK" : "")"); continue }
                        emit("DIFF \(label) pixels \(count) over8 \(big) of \(a.count / 4) box \(x0),\(y0),\(x1),\(y1) size \(w)x\(images[0].height)\(blank ? " OLDBLANK" : "")")
                        if big > 0, printed < 90, let png = sheet(images[0], images[1], .zero, dark: dark) {
                            printed += 1
                            let text = png.base64EncodedString()
                            var at = text.startIndex
                            while at < text.endIndex {
                                let end = text.index(at, offsetBy: 3000, limitedBy: text.endIndex) ?? text.endIndex
                                emit("PIC \(label.replacingOccurrences(of: " ", with: "__")) \(text[at..<end])")
                                at = end
                            }
                        }
                    } catch {
                        emit("FAIL \(id) \(name) \(String(describing: error).prefix(300))")
                    }
                }
            }
        }
    }
}
#endif
