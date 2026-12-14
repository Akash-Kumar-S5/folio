import Foundation
import CoreGraphics
let pid = Int32(CommandLine.arguments[1])!
let list = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as! [[String: Any]]
for w in list where (w[kCGWindowOwnerPID as String] as? Int32) == pid && (w[kCGWindowLayer as String] as? Int) == 0 {
  let b = w[kCGWindowBounds as String] as! NSDictionary
  let rect = CGRect(dictionaryRepresentation: b)!
  print(w[kCGWindowNumber as String]!, Int(rect.width), Int(rect.height))
}
