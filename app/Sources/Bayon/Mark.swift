import AppKit

/// The logo in one colour for the menu bar: bars of sound with the text cursor in the middle.
enum Mark {
    static let menuBar: NSImage = {
        let image = NSImage(size: NSSize(width: 18, height: 18), flipped: false) { _ in
            NSColor.black.setFill()
            func bar(_ x: CGFloat, _ height: CGFloat, _ width: CGFloat = 1.8) {
                let box = NSRect(x: x - width / 2, y: 9 - height / 2, width: width, height: height)
                NSBezierPath(roundedRect: box, xRadius: width / 2, yRadius: width / 2).fill()
            }
            bar(1.8, 4)
            bar(5, 9)
            bar(13, 9)
            bar(16.2, 4)
            // the cursor: a stem with two serifs
            bar(9, 15, 1.6)
            for y in [1.5, 16.5] as [CGFloat] {
                NSBezierPath(roundedRect: NSRect(x: 6.6, y: y - 0.75, width: 4.8, height: 1.5), xRadius: 0.75, yRadius: 0.75).fill()
            }
            return true
        }
        image.isTemplate = true
        image.accessibilityDescription = "Bayon"
        return image
    }()
}
