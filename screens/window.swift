// window <url> <width> <height> <light|dark> <mock.js> <where pictures go, without .png> <check.js> [sharp]
// Opens one screen in the WebView of this Mac. Nobody sees it, and it never takes the focus.
import Cocoa
import WebKit

let given = CommandLine.arguments
let size = NSRect(x: 0, y: 0, width: Double(given[2])!, height: Double(given[3])!)
let text = { (path: String) in try! String(contentsOfFile: path, encoding: .utf8) }

/// Gives back the colours at these points of the page, from 0 to 255.
@MainActor func picture(_ name: String, at points: [[Double]] = []) async -> [[Double]] {
  guard let shot = try? await view.takeSnapshot(configuration: nil) else { return [] }
  let map = NSBitmapImageRep(data: shot.tiffRepresentation!)!
  try? map.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: "\(given[6])\(name).png"))
  let sharp = Double(map.pixelsWide) / view.frame.width
  return points.map { point in
    guard let color = map.colorAt(x: Int(point[0] * sharp), y: Int(point[1] * sharp)) else { return [] }
    return [color.redComponent, color.greenComponent, color.blueComponent].map { $0 * 255 }
  }
}

/// To the page it has the focus, which it never takes. Without it WebKit gives no ring to a focus.
class Window: NSWindow {
  override var isKeyWindow: Bool { true }
  override func noResponder(for: Selector) {} // that would beep
}

/// A real click at a point of the page, or a real key as its number, its letter, and whether Control and Option are held.
@MainActor func press(_ given: [Any]) {
  let time = ProcessInfo.processInfo.systemUptime
  if let x = given[0] as? Double, let y = given[1] as? Double {
    let at = NSPoint(x: x, y: view.frame.height - y)
    for (type, force) in [(NSEvent.EventType.leftMouseDown, Float(1)), (.leftMouseUp, 0)] {
      window.sendEvent(NSEvent.mouseEvent(with: type, location: at, modifierFlags: [], timestamp: time, windowNumber: window.windowNumber, context: nil, eventNumber: 0, clickCount: 1, pressure: force)!)
    }
  } else {
    for type in [NSEvent.EventType.keyDown, .keyUp] {
      window.sendEvent(NSEvent.keyEvent(with: type, location: .zero, modifierFlags: given[2] as! Bool ? [.control, .option] : [], timestamp: time, windowNumber: window.windowNumber, context: nil, characters: given[1] as! String, charactersIgnoringModifiers: given[1] as! String, isARepeat: false, keyCode: UInt16(given[0] as! Double))!)
    }
  }
}

/// `shot` with a name and points for a check, `size`, which gives the window another height, or `[width, height]`, and `press`.
class Asked: NSObject, WKScriptMessageHandlerWithReply {
  func userContentController(_: WKUserContentController, didReceive message: WKScriptMessage) async -> (Any?, String?) {
    if message.name == "size" {
      let wanted = message.body as? [Double] ?? [size.width, message.body as! Double]
      window.setContentSize(NSSize(width: wanted[0], height: wanted[1]))
    } else if message.name == "press" {
      press(message.body as! [Any])
    } else {
      let wanted = message.body as! [Any]
      return (await picture("-\(wanted[0])", at: wanted[1] as! [[Double]]), nil)
    }
    return (true, nil)
  }
}

let app = NSApplication.shared
app.setActivationPolicy(.prohibited)
let setup = WKWebViewConfiguration()
setup.websiteDataStore = .nonPersistent()
setup.userContentController.addUserScript(WKUserScript(source: text(given[5]), injectionTime: .atDocumentStart, forMainFrameOnly: true))
for name in ["shot", "size", "press"] {
  setup.userContentController.addScriptMessageHandler(Asked(), contentWorld: .page, name: name)
}
let view = WKWebView(frame: size, configuration: setup)
// Behind other windows WebKit stops the animations, and nothing would ever open.
let occlusion = NSSelectorFromString("_setWindowOcclusionDetectionEnabled:")
if view.responds(to: occlusion) {
  typealias Set = @convention(c) (AnyObject, Selector, Bool) -> Void
  unsafeBitCast(view.method(for: occlusion), to: Set.self)(view, occlusion, false)
}
// For the README: two pixels for a point on any screen, and nothing behind the round corners.
if given.count > 8 {
  view.setValue(2, forKey: "overrideDeviceScaleFactor")
  view.setValue(false, forKey: "drawsBackground")
}
let window = Window(contentRect: size, styleMask: [.borderless], backing: .buffered, defer: false)
window.appearance = NSAppearance(named: given[4] == "dark" ? .darkAqua : .aqua)
window.alphaValue = 0
window.ignoresMouseEvents = true
window.collectionBehavior = [.transient, .ignoresCycle] // else Mission Control shows a dozen of them, by their names
window.contentView = view
window.makeFirstResponder(view)
window.orderBack(nil)

@MainActor func run() async {
  view.load(URLRequest(url: URL(string: given[1])!))
  for _ in 0..<150 { // a slow computer takes longer
    try? await Task.sleep(for: .milliseconds(200))
    if (try? await view.evaluateJavaScript("!!document.querySelector('main')")) as? Bool == true { break }
  }
  var said = ""
  do { said = try await view.callAsyncJavaScript(text(given[7]), contentWorld: .page) as? String ?? "" } catch { said = "THROW \(error)" }
  print(said)
  if said.contains("FAIL ") || said.contains("THROW ") { _ = await picture("") }
  exit(0)
}
Task { await run() }
app.run()
