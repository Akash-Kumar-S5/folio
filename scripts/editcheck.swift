#!/usr/bin/env swift
// Independent verifier for in-place PDF text edits (PDFKit + CoreGraphics + Foundation only).
// Usage: swift scripts/editcheck.swift <before.pdf> <after.pdf> <page_0_based> <old_text> <new_text>

import CoreGraphics
import CoreText
import Foundation
import PDFKit

struct CharInkReport: Encodable {
    let char: String
    let x: Double
    let y: Double
    let width: Double
    let height: Double
    let inkColumns: Int
    let inkPixels: Int
}

struct CheckA: Encodable {
    let passed: Bool
    let pageCountBefore: Int
    let pageCountAfter: Int
    let pageTextMatches: Bool
    let otherPagesUnchanged: Bool
    let mismatchedPages: [Int]
    let reason: String?
}

struct CheckB: Encodable {
    let passed: Bool
    let unionBboxDisplayed: [Double]
    let changedPixelsOutside: Int
    let totalPixelsOutside: Int
    let outsideDiffRatio: Double
    let reason: String?
}

struct CheckC: Encodable {
    let passed: Bool
    let nonSpaceChars: Int
    let emptyBoxChars: [String]
    let minInkColumns: Int
    let perChar: [CharInkReport]
    let reason: String?
}

struct FontResourceMeta: Encodable {
    let resource: String
    let baseFont: String
    let subtype: String
    let encoding: String?
    let embedded: Bool
    let subset: Bool
    let toUnicode: Bool
}

struct CheckD: Encodable {
    let passed: Bool
    let beforeFontResource: String?
    let afterFontResource: String?
    let afterFontResourcesAll: [String]
    let sameFontResource: Bool
    let beforeFontMeta: FontResourceMeta?
    let afterFontMeta: FontResourceMeta?
    let fontcheckError: String?
    let reason: String?
}

struct EditCheckReport: Encodable {
    let passed: Bool
    let beforePdf: String
    let afterPdf: String
    let page: Int
    let oldText: String
    let newText: String
    let checkA: CheckA
    let checkB: CheckB
    let checkC: CheckC
    let checkD: CheckD
}

func emitJSONAndExit(_ report: EditCheckReport) -> Never {
    let encoder = JSONEncoder()
    encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
    encoder.keyEncodingStrategy = .convertToSnakeCase
    if let data = try? encoder.encode(report), let str = String(data: data, encoding: .utf8) {
        print(str)
    }
    exit(report.passed ? 0 : 1)
}

func failUsage(_ msg: String) -> Never {
    let payload: [String: Any] = ["passed": false, "error": msg]
    if let data = try? JSONSerialization.data(withJSONObject: payload, options: [.prettyPrinted, .sortedKeys]),
       let str = String(data: data, encoding: .utf8) {
        print(str)
    } else {
        fputs("{\"passed\": false, \"error\": \"\(msg)\"}\n", stderr)
    }
    exit(2)
}

func canonicalForTextCheck(_ s: String) -> String {
    var out = s
        .replacingOccurrences(of: "\r\n", with: "\n")
        .replacingOccurrences(of: "\r", with: "\n")
    // Expand typographic ligature scalars before NFKC so ligatures match ASCII sequences cleanly.
    let ligatures: [(String, String)] = [
        ("\u{FB00}", "ff"),
        ("\u{FB01}", "fi"),
        ("\u{FB02}", "fl"),
        ("\u{FB03}", "ffi"),
        ("\u{FB04}", "ffl"),
        ("\u{FB05}", "st"),
        ("\u{FB06}", "st"),
    ]
    for (lig, ascii) in ligatures {
        if out.contains(lig) {
            out = out.replacingOccurrences(of: lig, with: ascii)
        }
    }
    return out.precomposedStringWithCompatibilityMapping
}

func normalizeText(_ s: String) -> String {
    canonicalForTextCheck(s)
}

// MARK: - 2x Page Rendering (Displayed orientation via PDFPage.draw)

struct RenderedBitmap {
    let width: Int
    let height: Int
    let scale: CGFloat
    let displayedOrigin: CGPoint
    let transformToDisplayed: CGAffineTransform
    let rgba: [UInt8]
}

func renderPage2x(_ page: PDFPage) -> RenderedBitmap? {
    let scale: CGFloat = 2.0
    let media = page.bounds(for: .mediaBox)
    let tr = page.transform(for: .mediaBox)
    let displayed = media.applying(tr)

    let width = max(1, Int(ceil(displayed.width * scale)))
    let height = max(1, Int(ceil(displayed.height * scale)))
    var rgba = [UInt8](repeating: 255, count: width * height * 4)

    let colorSpace = CGColorSpaceCreateDeviceRGB()
    let bitmapInfo = CGBitmapInfo.byteOrder32Big.rawValue | CGImageAlphaInfo.premultipliedLast.rawValue
    guard let ctx = rgba.withUnsafeMutableBytes({ ptr -> CGContext? in
        guard let base = ptr.baseAddress else { return nil }
        return CGContext(
            data: base,
            width: width,
            height: height,
            bitsPerComponent: 8,
            bytesPerRow: width * 4,
            space: colorSpace,
            bitmapInfo: bitmapInfo
        )
    }) else {
        return nil
    }

    ctx.setFillColor(red: 1.0, green: 1.0, blue: 1.0, alpha: 1.0)
    ctx.fill(CGRect(x: 0, y: 0, width: width, height: height))

    ctx.saveGState()
    ctx.scaleBy(x: scale, y: scale)
    ctx.translateBy(x: -displayed.minX, y: -displayed.minY)
    page.draw(with: .mediaBox, to: ctx)
    ctx.restoreGState()

    return RenderedBitmap(
        width: width,
        height: height,
        scale: scale,
        displayedOrigin: displayed.origin,
        transformToDisplayed: tr,
        rgba: rgba
    )
}

func pdfRectToPixelBox(_ rawPdfRect: CGRect, bitmap: RenderedBitmap, padPts: CGFloat) -> (x0: Int, y0: Int, x1: Int, y1: Int) {
    let disp = rawPdfRect.applying(bitmap.transformToDisplayed).insetBy(dx: -padPts, dy: -padPts)
    let sx = bitmap.scale
    // CGContext CGBitmapContext row 0 is top of image (y_pixel = height - (y_disp - originY)*scale).
    let px0 = max(0, Int(floor((disp.minX - bitmap.displayedOrigin.x) * sx)))
    let px1 = min(bitmap.width, Int(ceil((disp.maxX - bitmap.displayedOrigin.x) * sx)))
    let py0 = max(0, bitmap.height - Int(ceil((disp.maxY - bitmap.displayedOrigin.y) * sx)))
    let py1 = min(bitmap.height, bitmap.height - Int(floor((disp.minY - bitmap.displayedOrigin.y) * sx)))
    return (px0, py0, max(px0, px1), max(py0, py1))
}

struct CanonicalProjection {
    let rawNS: NSString
    let canon: String
    /// Maps each Character index in `canon` to its UTF-16 NSRange in `rawNS`.
    let utf16Ranges: [NSRange]
}

func buildCanonicalProjection(_ raw: String) -> CanonicalProjection {
    let rawNS = raw as NSString
    var canon = ""
    var utf16Ranges: [NSRange] = []
    var utf16Pos = 0
    for ch in raw {
        let chLen = (String(ch) as NSString).length
        let mapped = canonicalForTextCheck(String(ch))
        let r = NSRange(location: utf16Pos, length: chLen)
        for mch in mapped {
            canon.append(mch)
            utf16Ranges.append(r)
        }
        utf16Pos += chLen
    }
    return CanonicalProjection(rawNS: rawNS, canon: canon, utf16Ranges: utf16Ranges)
}

/// Find UTF-16 NSRanges matching `needle` inside `proj.canon`, plus canonical index ranges.
/// Handles exact substring, whitespace-collapsed match, and optional tracked/letter-spaced
/// matching where every internal word break in `needle` still maps to whitespace in `proj.canon`.
func findCanonicalMatches(in proj: CanonicalProjection, needle: String, allowTracked: Bool) -> [(canonRange: Range<Int>, utf16Range: NSRange)] {
    let canonNeedle = canonicalForTextCheck(needle)
    let trimmed = canonNeedle.trimmingCharacters(in: .whitespacesAndNewlines)
    if trimmed.isEmpty { return [] }

    let chars = Array(proj.canon)
    func toUTF16(_ start: Int, _ end: Int) -> NSRange? {
        guard start >= 0, end > start, end <= proj.utf16Ranges.count else { return nil }
        let first = proj.utf16Ranges[start]
        let last = proj.utf16Ranges[end - 1]
        return NSRange(location: first.location, length: (last.location + last.length) - first.location)
    }

    // 1. Exact canonical matches (try full needle, then trimmed if whitespace-bounded)
    for target in (canonNeedle == trimmed ? [canonNeedle] : [canonNeedle, trimmed]) {
        var results: [(Range<Int>, NSRange)] = []
        var searchStart = proj.canon.startIndex
        while searchStart < proj.canon.endIndex,
              let r = proj.canon.range(of: target, range: searchStart..<proj.canon.endIndex) {
            let s = proj.canon.distance(from: proj.canon.startIndex, to: r.lowerBound)
            let e = proj.canon.distance(from: proj.canon.startIndex, to: r.upperBound)
            if let ur = toUTF16(s, e) { results.append((s..<e, ur)) }
            searchStart = r.upperBound
        }
        if !results.isEmpty { return results }
    }

    // 2. Whitespace-collapsed canonical match
    var colChars: [Character] = []
    var colMap: [Int] = []
    var prevWS = false
    for (i, ch) in chars.enumerated() {
        if ch.isWhitespace || ch.isNewline {
            if !prevWS {
                colChars.append(" ")
                colMap.append(i)
                prevWS = true
            }
        } else {
            colChars.append(ch)
            colMap.append(i)
            prevWS = false
        }
    }
    let colFull = String(colChars)
    let colTarget = String(trimmed.reduce(into: [Character]()) { acc, ch in
        if ch.isWhitespace || ch.isNewline {
            if acc.last != " " { acc.append(" ") }
        } else {
            acc.append(ch)
        }
    })
    if !colTarget.isEmpty {
        var results: [(Range<Int>, NSRange)] = []
        var searchStart = colFull.startIndex
        while searchStart < colFull.endIndex,
              let r = colFull.range(of: colTarget, range: searchStart..<colFull.endIndex) {
            let cs = colFull.distance(from: colFull.startIndex, to: r.lowerBound)
            let ce = colFull.distance(from: colFull.startIndex, to: r.upperBound)
            let origStart = colMap[cs]
            let origEnd = colMap[ce - 1] + 1
            if let ur = toUTF16(origStart, origEnd) { results.append((origStart..<origEnd, ur)) }
            searchStart = r.upperBound
        }
        if !results.isEmpty { return results }
    }

    // 3. Tracked / letter-spaced match: extra whitespace inside page text is tolerated,
    //    but internal word spaces in `trimmed` must still correspond to >=1 whitespace in page text
    //    (so dropped internal spaces like "$1,200.00$1," NEVER falsely match "$1,200.00 $1,").
    guard allowTracked else { return [] }
    var noWS: [Character] = []
    var noWSMap: [Int] = []
    for (i, ch) in chars.enumerated() where !(ch.isWhitespace || ch.isNewline) {
        noWS.append(ch)
        noWSMap.append(i)
    }
    let fullNoWS = String(noWS)
    var targetNoWSChars: [Character] = []
    var requiredWSBeforeIdx: [Int] = [] // indices into targetNoWSChars that had whitespace before them in `trimmed`
    var sawWS = false
    for ch in trimmed {
        if ch.isWhitespace || ch.isNewline {
            sawWS = true
        } else {
            if sawWS && !targetNoWSChars.isEmpty {
                requiredWSBeforeIdx.append(targetNoWSChars.count)
            }
            targetNoWSChars.append(ch)
            sawWS = false
        }
    }
    let targetNoWS = String(targetNoWSChars)
    guard !targetNoWS.isEmpty else { return [] }

    var results: [(Range<Int>, NSRange)] = []
    var searchStart = fullNoWS.startIndex
    while searchStart < fullNoWS.endIndex,
          let r = fullNoWS.range(of: targetNoWS, range: searchStart..<fullNoWS.endIndex) {
        let ns = fullNoWS.distance(from: fullNoWS.startIndex, to: r.lowerBound)
        let ne = fullNoWS.distance(from: fullNoWS.startIndex, to: r.upperBound)
        var wordSpacesPreserved = true
        for relIdx in requiredWSBeforeIdx {
            let prevOrig = noWSMap[ns + relIdx - 1]
            let curOrig = noWSMap[ns + relIdx]
            if curOrig == prevOrig + 1 {
                wordSpacesPreserved = false
                break
            }
        }
        if wordSpacesPreserved {
            let origStart = noWSMap[ns]
            let origEnd = noWSMap[ne - 1] + 1
            if let ur = toUTF16(origStart, origEnd) { results.append((origStart..<origEnd, ur)) }
        }
        searchStart = r.upperBound
    }
    return results
}

func findAllSelectionBounds(doc: PDFDocument, page: PDFPage, text: String, allowTracked: Bool = true) -> [(selection: PDFSelection, bounds: CGRect)] {
    var results: [(selection: PDFSelection, bounds: CGRect)] = []
    let matches = doc.findString(text, withOptions: [])
    for sel in matches where sel.pages.contains(where: { $0 === page }) {
        let b = sel.bounds(for: page)
        if !b.isEmpty {
            results.append((sel, b))
        }
    }
    if !results.isEmpty { return results }
    guard let pageStr = page.string, !pageStr.isEmpty else { return [] }
    let proj = buildCanonicalProjection(pageStr)
    for m in findCanonicalMatches(in: proj, needle: text, allowTracked: allowTracked) {
        if let sel = page.selection(for: m.utf16Range) {
            let b = sel.bounds(for: page)
            if !b.isEmpty {
                results.append((sel, b))
            }
        }
    }
    return results
}

func findSelectionBounds(doc: PDFDocument, page: PDFPage, text: String, allowTracked: Bool = true) -> (selection: PDFSelection, bounds: CGRect)? {
    findAllSelectionBounds(doc: doc, page: page, text: text, allowTracked: allowTracked).first
}

// MARK: - Content Stream Font Scanner (CGPDFScanner + /Encoding + /ToUnicode)

struct FontEncodingInfo {
    var encodingName: String?
    var differences: [UInt8: String] = [:]
    var toUnicode: [UInt32: String] = [:]
    var isTwoByte: Bool = false
}

func glyphNameToUnicode(_ name: String) -> String? {
    let table: [String: String] = [
        "space": " ", "exclam": "!", "quotedbl": "\"", "numbersign": "#", "dollar": "$",
        "percent": "%", "ampersand": "&", "quotesingle": "'", "parenleft": "(", "parenright": ")",
        "asterisk": "*", "plus": "+", "comma": ",", "hyphen": "-", "period": ".", "slash": "/",
        "zero": "0", "one": "1", "two": "2", "three": "3", "four": "4", "five": "5",
        "six": "6", "seven": "7", "eight": "8", "nine": "9", "colon": ":", "semicolon": ";",
        "less": "<", "equal": "=", "greater": ">", "question": "?", "at": "@",
        "bracketleft": "[", "backslash": "\\", "bracketright": "]", "asciicircum": "^",
        "underscore": "_", "grave": "`", "braceleft": "{", "bar": "|", "braceright": "}",
        "asciitilde": "~", "endash": "\u{2013}", "emdash": "\u{2014}", "bullet": "\u{2022}",
        "quotedblleft": "\u{201C}", "quotedblright": "\u{201D}", "quoteleft": "\u{2018}",
        "quoteright": "\u{2019}", "Euro": "\u{20AC}", "ellipsis": "\u{2026}",
        "trademark": "\u{2122}", "copyright": "\u{00A9}", "registered": "\u{00AE}",
        "degree": "\u{00B0}", "minus": "\u{2212}", "fi": "\u{FB01}", "fl": "\u{FB02}",
        "Agrave": "À", "Aacute": "Á", "Acircumflex": "Â", "Atilde": "Ã", "Adieresis": "Ä", "Aring": "Å",
        "Ccedilla": "Ç", "Egrave": "È", "Eacute": "É", "Ecircumflex": "Ê", "Edieresis": "Ë",
        "Igrave": "Ì", "Iacute": "Í", "Icircumflex": "Î", "Idieresis": "Ï", "Ntilde": "Ñ",
        "Ograve": "Ò", "Oacute": "Ó", "Ocircumflex": "Ô", "Otilde": "Õ", "Odieresis": "Ö",
        "Ugrave": "Ù", "Uacute": "Ú", "Ucircumflex": "Û", "Udieresis": "Ü",
        "agrave": "à", "aacute": "á", "acircumflex": "â", "atilde": "ã", "adieresis": "ä", "aring": "å",
        "ccedilla": "ç", "egrave": "è", "eacute": "é", "ecircumflex": "ê", "edieresis": "ë",
        "igrave": "ì", "iacute": "í", "icircumflex": "î", "idieresis": "ï", "ntilde": "ñ",
        "ograve": "ò", "oacute": "ó", "ocircumflex": "ô", "otilde": "õ", "odieresis": "ö",
        "ugrave": "ù", "uacute": "ú", "ucircumflex": "û", "udieresis": "ü",
        "germandbls": "ß", "section": "§", "dagger": "†", "daggerdbl": "‡",
    ]
    if let s = table[name] { return s }
    if name.count == 1 { return name }
    if name.hasPrefix("uni"), name.count == 7, let v = UInt32(name.dropFirst(3), radix: 16), let sc = UnicodeScalar(v) {
        return String(sc)
    }
    if name.hasPrefix("u"), name.count >= 5, let v = UInt32(name.dropFirst(1), radix: 16), let sc = UnicodeScalar(v) {
        return String(sc)
    }
    return nil
}

func parseToUnicodeCMap(_ data: Data) -> (map: [UInt32: String], twoByte: Bool) {
    guard let text = String(data: data, encoding: .utf8) ?? String(data: data, encoding: .isoLatin1) else {
        return ([:], false)
    }
    var map: [UInt32: String] = [:]
    var twoByte = false

    func decodeUtf16Hex(_ hexRaw: String) -> String {
        let s = hexRaw
        if s.isEmpty { return "" }
        if s.count <= 4, let v = UInt32(s, radix: 16), let sc = UnicodeScalar(v) {
            return String(sc)
        }
        var units: [UInt16] = []
        var idx = s.startIndex
        while idx < s.endIndex {
            let step = min(4, s.distance(from: idx, to: s.endIndex))
            let next = s.index(idx, offsetBy: step)
            if let u = UInt16(s[idx..<next], radix: 16) {
                units.append(u)
            }
            idx = next
        }
        return String(utf16CodeUnits: units, count: units.count)
    }

    func incrementHex(_ hexRaw: String, by delta: UInt32) -> String {
        if hexRaw.count <= 4, let v = UInt32(hexRaw, radix: 16) {
            return String(format: "%0\(max(2, hexRaw.count))X", v &+ delta)
        }
        // Increment the last 16-bit code unit for multi-codepoint targets
        let splitIdx = hexRaw.index(hexRaw.endIndex, offsetBy: -4)
        let prefix = String(hexRaw[..<splitIdx])
        let tail = String(hexRaw[splitIdx...])
        if let v = UInt32(tail, radix: 16) {
            return prefix + String(format: "%04X", (v &+ delta) & 0xFFFF)
        }
        return hexRaw
    }

    // Tokenize CMap into <hex>, [, ], or identifier tokens regardless of whitespace.
    enum CMapTok {
        case hex(String)
        case lbracket
        case rbracket
        case word(String)
    }
    var toks: [CMapTok] = []
    let chars = Array(text)
    var i = 0
    while i < chars.count {
        let c = chars[i]
        if c.isWhitespace {
            i += 1
        } else if c == "%" {
            while i < chars.count && chars[i] != "\n" && chars[i] != "\r" { i += 1 }
        } else if c == "<" {
            i += 1
            var hex = ""
            while i < chars.count && chars[i] != ">" {
                if !chars[i].isWhitespace { hex.append(chars[i]) }
                i += 1
            }
            if i < chars.count { i += 1 }
            toks.append(.hex(hex))
        } else if c == "[" {
            toks.append(.lbracket)
            i += 1
        } else if c == "]" {
            toks.append(.rbracket)
            i += 1
        } else {
            var w = ""
            while i < chars.count && !chars[i].isWhitespace && chars[i] != "<" && chars[i] != "[" && chars[i] != "]" && chars[i] != "%" {
                w.append(chars[i])
                i += 1
            }
            toks.append(.word(w))
        }
    }

    var ti = 0
    while ti < toks.count {
        guard case .word(let kw) = toks[ti] else { ti += 1; continue }
        if kw == "begincodespacerange" {
            ti += 1
            while ti < toks.count {
                if case .word("endcodespacerange") = toks[ti] { ti += 1; break }
                if ti + 1 < toks.count, case .hex(let lo) = toks[ti], case .hex(let hi) = toks[ti + 1] {
                    if lo.count >= 4 || hi.count >= 4 { twoByte = true }
                    ti += 2
                } else {
                    ti += 1
                }
            }
        } else if kw == "beginbfchar" {
            ti += 1
            while ti < toks.count {
                if case .word("endbfchar") = toks[ti] { ti += 1; break }
                if ti + 1 < toks.count, case .hex(let src) = toks[ti], case .hex(let dst) = toks[ti + 1] {
                    if src.count >= 4 { twoByte = true }
                    if let code = UInt32(src, radix: 16) {
                        map[code] = decodeUtf16Hex(dst)
                    }
                    ti += 2
                } else {
                    ti += 1
                }
            }
        } else if kw == "beginbfrange" {
            ti += 1
            while ti < toks.count {
                if case .word("endbfrange") = toks[ti] { ti += 1; break }
                if ti + 2 < toks.count, case .hex(let sHex) = toks[ti], case .hex(let eHex) = toks[ti + 1] {
                    if sHex.count >= 4 || eHex.count >= 4 { twoByte = true }
                    guard let start = UInt32(sHex, radix: 16), let end = UInt32(eHex, radix: 16), start <= end else {
                        ti += 2
                        continue
                    }
                    if case .hex(let dstHex) = toks[ti + 2] {
                        for offset in 0...(end - start) {
                            map[start + offset] = decodeUtf16Hex(incrementHex(dstHex, by: offset))
                        }
                        ti += 3
                    } else if case .lbracket = toks[ti + 2] {
                        var ai = ti + 3
                        var offset: UInt32 = 0
                        while ai < toks.count {
                            if case .rbracket = toks[ai] { ai += 1; break }
                            if case .hex(let itemHex) = toks[ai], start + offset <= end {
                                map[start + offset] = decodeUtf16Hex(itemHex)
                                offset += 1
                            }
                            ai += 1
                        }
                        ti = ai
                    } else {
                        ti += 2
                    }
                } else {
                    ti += 1
                }
            }
        } else {
            ti += 1
        }
    }
    return (map, twoByte)
}

func findInheritedResources(cgPage: CGPDFPage) -> CGPDFDictionaryRef? {
    guard var cur = cgPage.dictionary else { return nil }
    var resDict: CGPDFDictionaryRef?
    if CGPDFDictionaryGetDictionary(cur, "Resources", &resDict), let res = resDict {
        return res
    }
    for _ in 0..<16 {
        var parent: CGPDFDictionaryRef?
        guard CGPDFDictionaryGetDictionary(cur, "Parent", &parent), let p = parent else { break }
        if CGPDFDictionaryGetDictionary(p, "Resources", &resDict), let res = resDict {
            return res
        }
        cur = p
    }
    return nil
}

func ctFontGIDToUnicode(fd: CGPDFDictionaryRef) -> [UInt32: String] {
    var ctFont: CTFont?
    // 1. Prefer embedded FontFile2 stream on DescendantFonts[0]/FontDescriptor
    var descArr: CGPDFArrayRef?
    if CGPDFDictionaryGetArray(fd, "DescendantFonts", &descArr), let da = descArr, CGPDFArrayGetCount(da) > 0 {
        var cidDict: CGPDFDictionaryRef?
        if CGPDFArrayGetDictionary(da, 0, &cidDict), let cid = cidDict {
            var fontDesc: CGPDFDictionaryRef?
            if CGPDFDictionaryGetDictionary(cid, "FontDescriptor", &fontDesc), let fdesc = fontDesc {
                var ff2: CGPDFStreamRef?
                var fmt = CGPDFDataFormat.raw
                if CGPDFDictionaryGetStream(fdesc, "FontFile2", &ff2), let s = ff2,
                   let cfData = CGPDFStreamCopyData(s, &fmt),
                   let dp = CGDataProvider(data: cfData),
                   let cgFont = CGFont(dp) {
                    ctFont = CTFontCreateWithGraphicsFont(cgFont, 12.0, nil, nil)
                }
            }
        }
    }
    // 2. Fallback to system CTFont by stripped /BaseFont name (handles FontFile3 CIDFontType0C)
    if ctFont == nil {
        var bfPtr: UnsafePointer<Int8>?
        if CGPDFDictionaryGetName(fd, "BaseFont", &bfPtr), let p = bfPtr {
            var name = String(cString: p)
            if let plusIdx = name.firstIndex(of: "+"), name.distance(from: name.startIndex, to: plusIdx) == 6 {
                name = String(name[name.index(after: plusIdx)...])
            }
            ctFont = CTFontCreateWithName(name as CFString, 12.0, nil)
        }
    }
    guard let ct = ctFont else { return [:] }
    var chars = (0x0020..<0x10000).map { UniChar($0) }
    var glyphs = [CGGlyph](repeating: 0, count: chars.count)
    CTFontGetGlyphsForCharacters(ct, &chars, &glyphs, chars.count)
    var out: [UInt32: String] = [:]
    for i in 0..<chars.count {
        let g = UInt32(glyphs[i])
        if g != 0 && out[g] == nil, let sc = UnicodeScalar(Int(chars[i])) {
            out[g] = String(sc)
        }
    }
    return out
}

func loadFontEncodings(fromResources res: CGPDFDictionaryRef?) -> [String: FontEncodingInfo] {
    guard let res else { return [:] }
    var fontDict: CGPDFDictionaryRef?
    guard CGPDFDictionaryGetDictionary(res, "Font", &fontDict), let fonts = fontDict else { return [:] }

    final class Box {
        var map: [String: FontEncodingInfo] = [:]
        var ctCache: [String: [UInt32: String]] = [:]
    }
    let box = Box()
    let ctxPtr = Unmanaged.passUnretained(box).toOpaque()
    CGPDFDictionaryApplyFunction(fonts, { keyPtr, obj, infoPtr in
        guard let infoPtr else { return }
        let b = Unmanaged<Box>.fromOpaque(infoPtr).takeUnretainedValue()
        let key = String(cString: keyPtr)
        var fDict: CGPDFDictionaryRef?
        guard CGPDFObjectGetValue(obj, .dictionary, &fDict), let fd = fDict else { return }

        var enc = FontEncodingInfo()
        var subPtr: UnsafePointer<Int8>?
        if CGPDFDictionaryGetName(fd, "Subtype", &subPtr), let s = subPtr, String(cString: s) == "Type0" {
            enc.isTwoByte = true
        }
        var encNamePtr: UnsafePointer<Int8>?
        var encDictRef: CGPDFDictionaryRef?
        if CGPDFDictionaryGetName(fd, "Encoding", &encNamePtr), let e = encNamePtr {
            let ename = String(cString: e)
            enc.encodingName = ename
            if ename == "Identity-H" || ename == "Identity-V" { enc.isTwoByte = true }
        } else if CGPDFDictionaryGetDictionary(fd, "Encoding", &encDictRef), let ed = encDictRef {
            var basePtr: UnsafePointer<Int8>?
            if CGPDFDictionaryGetName(ed, "BaseEncoding", &basePtr), let be = basePtr {
                enc.encodingName = String(cString: be)
            }
            var diffArr: CGPDFArrayRef?
            if CGPDFDictionaryGetArray(ed, "Differences", &diffArr), let da = diffArr {
                var code = 0
                let n = CGPDFArrayGetCount(da)
                for i in 0..<n {
                    var numVal: CGPDFInteger = 0
                    var nmPtr: UnsafePointer<Int8>?
                    if CGPDFArrayGetInteger(da, i, &numVal) {
                        code = Int(numVal)
                    } else if CGPDFArrayGetName(da, i, &nmPtr), let np = nmPtr {
                        if code >= 0 && code <= 255, let uni = glyphNameToUnicode(String(cString: np)) {
                            enc.differences[UInt8(code)] = uni
                        }
                        code += 1
                    }
                }
            }
        }
        var tuStream: CGPDFStreamRef?
        if CGPDFDictionaryGetStream(fd, "ToUnicode", &tuStream), let tu = tuStream {
            var fmt = CGPDFDataFormat.raw
            if let cfData = CGPDFStreamCopyData(tu, &fmt) {
                let parsed = parseToUnicodeCMap(cfData as Data)
                enc.toUnicode = parsed.map
                if parsed.twoByte { enc.isTwoByte = true }
            }
        }
        if enc.isTwoByte && enc.toUnicode.isEmpty && (enc.encodingName == "Identity-H" || enc.encodingName == "Identity-V") {
            var bfPtr: UnsafePointer<Int8>?
            let cacheKey = CGPDFDictionaryGetName(fd, "BaseFont", &bfPtr) ? bfPtr.map { String(cString: $0) } ?? key : key
            if let cached = b.ctCache[cacheKey] {
                enc.toUnicode = cached
            } else {
                let built = ctFontGIDToUnicode(fd: fd)
                b.ctCache[cacheKey] = built
                enc.toUnicode = built
            }
        }
        b.map[key] = enc
    }, ctxPtr)
    return box.map
}

func loadFontEncodings(cgPage: CGPDFPage) -> [String: FontEncodingInfo] {
    loadFontEncodings(fromResources: findInheritedResources(cgPage: cgPage))
}

func decodePdfBytes(_ bytes: Data, font: FontEncodingInfo?) -> String {
    if let font, font.isTwoByte {
        var out = ""
        var i = 0
        while i + 1 < bytes.count {
            let code = (UInt32(bytes[i]) << 8) | UInt32(bytes[i + 1])
            if let s = font.toUnicode[code] {
                out.append(s)
            } else if let sc = UnicodeScalar(code) {
                out.append(Character(sc))
            }
            i += 2
        }
        return out
    }
    if let font, !font.toUnicode.isEmpty {
        let fallbackEnc: String.Encoding = (font.encodingName == "WinAnsiEncoding") ? .windowsCP1252 : .macOSRoman
        var out = ""
        for b in bytes {
            if let s = font.toUnicode[UInt32(b)] {
                out.append(s)
            } else if let s = font.differences[b] {
                out.append(s)
            } else if let s = String(data: Data([b]), encoding: fallbackEnc) {
                out.append(s)
            } else {
                out.append(Character(UnicodeScalar(b)))
            }
        }
        return out
    }
    let encoding: String.Encoding = (font?.encodingName == "WinAnsiEncoding") ? .windowsCP1252 : .macOSRoman
    if let font, !font.differences.isEmpty {
        var out = ""
        for b in bytes {
            if let s = font.differences[b] {
                out.append(s)
            } else if let s = String(data: Data([b]), encoding: encoding) {
                out.append(s)
            }
        }
        return out
    }
    return String(data: bytes, encoding: encoding) ?? String(data: bytes, encoding: .isoLatin1) ?? ""
}

struct TextRunOp {
    let font: String
    let text: String
}

final class ScanState {
    let fonts: [String: FontEncodingInfo]
    var fontStack: [String] = []
    var currentFont: String = ""
    var ops: [TextRunOp] = []
    var currentBlockId: Int = 0
    var blocks: [[TextRunOp]] = []
    var activeRuns: [TextRunOp] = []

    init(fonts: [String: FontEncodingInfo]) { self.fonts = fonts }

    func appendShow(_ text: String) {
        guard !text.isEmpty else { return }
        if let last = activeRuns.last, last.font == currentFont {
            activeRuns[activeRuns.count - 1] = TextRunOp(font: currentFont, text: last.text + text)
        } else {
            activeRuns.append(TextRunOp(font: currentFont, text: text))
        }
        ops.append(TextRunOp(font: currentFont, text: text))
    }

    func flushLineBreak() {
        if !activeRuns.isEmpty {
            blocks.append(activeRuns)
            activeRuns = []
        }
    }
}

func scanPageContentStream(_ cgPage: CGPDFPage) -> [[TextRunOp]] {
    let state = ScanState(fonts: loadFontEncodings(cgPage: cgPage))
    let table = CGPDFOperatorTableCreate()!

    CGPDFOperatorTableSetCallback(table, "q") { _, info in
        let st = Unmanaged<ScanState>.fromOpaque(info!).takeUnretainedValue()
        st.fontStack.append(st.currentFont)
    }
    CGPDFOperatorTableSetCallback(table, "Q") { _, info in
        let st = Unmanaged<ScanState>.fromOpaque(info!).takeUnretainedValue()
        if let prev = st.fontStack.popLast() { st.currentFont = prev }
    }
    CGPDFOperatorTableSetCallback(table, "BT") { _, info in
        let st = Unmanaged<ScanState>.fromOpaque(info!).takeUnretainedValue()
        st.flushLineBreak()
    }
    CGPDFOperatorTableSetCallback(table, "ET") { _, info in
        let st = Unmanaged<ScanState>.fromOpaque(info!).takeUnretainedValue()
        st.flushLineBreak()
    }
    CGPDFOperatorTableSetCallback(table, "Td") { scanner, info in
        let st = Unmanaged<ScanState>.fromOpaque(info!).takeUnretainedValue()
        var ty: CGPDFReal = 0
        var tx: CGPDFReal = 0
        CGPDFScannerPopNumber(scanner, &ty)
        CGPDFScannerPopNumber(scanner, &tx)
        if abs(ty) > 0.5 { st.flushLineBreak() }
    }
    CGPDFOperatorTableSetCallback(table, "TD") { scanner, info in
        let st = Unmanaged<ScanState>.fromOpaque(info!).takeUnretainedValue()
        var ty: CGPDFReal = 0
        var tx: CGPDFReal = 0
        CGPDFScannerPopNumber(scanner, &ty)
        CGPDFScannerPopNumber(scanner, &tx)
        if abs(ty) > 0.5 { st.flushLineBreak() }
    }
    CGPDFOperatorTableSetCallback(table, "T*") { _, info in
        let st = Unmanaged<ScanState>.fromOpaque(info!).takeUnretainedValue()
        st.flushLineBreak()
    }
    CGPDFOperatorTableSetCallback(table, "Tm") { scanner, info in
        let st = Unmanaged<ScanState>.fromOpaque(info!).takeUnretainedValue()
        var f: CGPDFReal = 0
        for _ in 0..<6 { CGPDFScannerPopNumber(scanner, &f) }
        // Only flush if previous runs already look non-empty and line jumped; wait: Quartz emits Tm between words on same line!
        _ = st
    }
    CGPDFOperatorTableSetCallback(table, "Tf") { scanner, info in
        let st = Unmanaged<ScanState>.fromOpaque(info!).takeUnretainedValue()
        var size: CGPDFReal = 0
        var namePtr: UnsafePointer<Int8>?
        CGPDFScannerPopNumber(scanner, &size)
        if CGPDFScannerPopName(scanner, &namePtr), let p = namePtr {
            st.currentFont = String(cString: p)
        }
    }
    CGPDFOperatorTableSetCallback(table, "Tj") { scanner, info in
        let st = Unmanaged<ScanState>.fromOpaque(info!).takeUnretainedValue()
        var s: CGPDFStringRef?
        if CGPDFScannerPopString(scanner, &s), let s {
            let len = CGPDFStringGetLength(s)
            if let ptr = CGPDFStringGetBytePtr(s) {
                let data = Data(bytes: ptr, count: len)
                st.appendShow(decodePdfBytes(data, font: st.fonts[st.currentFont]))
            }
        }
    }
    CGPDFOperatorTableSetCallback(table, "'") { scanner, info in
        let st = Unmanaged<ScanState>.fromOpaque(info!).takeUnretainedValue()
        st.flushLineBreak()
        var s: CGPDFStringRef?
        if CGPDFScannerPopString(scanner, &s), let s {
            let len = CGPDFStringGetLength(s)
            if let ptr = CGPDFStringGetBytePtr(s) {
                let data = Data(bytes: ptr, count: len)
                st.appendShow(decodePdfBytes(data, font: st.fonts[st.currentFont]))
            }
        }
    }
    CGPDFOperatorTableSetCallback(table, "\"") { scanner, info in
        let st = Unmanaged<ScanState>.fromOpaque(info!).takeUnretainedValue()
        st.flushLineBreak()
        var s: CGPDFStringRef?
        var aw: CGPDFReal = 0
        var ac: CGPDFReal = 0
        if CGPDFScannerPopString(scanner, &s), let s {
            CGPDFScannerPopNumber(scanner, &ac)
            CGPDFScannerPopNumber(scanner, &aw)
            let len = CGPDFStringGetLength(s)
            if let ptr = CGPDFStringGetBytePtr(s) {
                let data = Data(bytes: ptr, count: len)
                st.appendShow(decodePdfBytes(data, font: st.fonts[st.currentFont]))
            }
        }
    }
    CGPDFOperatorTableSetCallback(table, "TJ") { scanner, info in
        let st = Unmanaged<ScanState>.fromOpaque(info!).takeUnretainedValue()
        var arr: CGPDFArrayRef?
        if CGPDFScannerPopArray(scanner, &arr), let arr {
            var combined = ""
            let count = CGPDFArrayGetCount(arr)
            for i in 0..<count {
                var s: CGPDFStringRef?
                if CGPDFArrayGetString(arr, i, &s), let s {
                    let len = CGPDFStringGetLength(s)
                    if let ptr = CGPDFStringGetBytePtr(s) {
                        let data = Data(bytes: ptr, count: len)
                        combined.append(decodePdfBytes(data, font: st.fonts[st.currentFont]))
                    }
                }
            }
            st.appendShow(combined)
        }
    }

    let cs = CGPDFContentStreamCreateWithPage(cgPage)
    let scanner = CGPDFScannerCreate(cs, table, Unmanaged.passUnretained(state).toOpaque())
    CGPDFScannerScan(scanner)
    CGPDFScannerRelease(scanner)
    CGPDFContentStreamRelease(cs)
    stFlushFinal: do { state.flushLineBreak() }
    return state.blocks
}

struct RunMatchCandidate {
    let charRange: Range<Int>
    let fonts: [String]
}

func findRunMatchCandidates(runs: [TextRunOp], needle: String) -> [RunMatchCandidate] {
    let rawTarget = canonicalForTextCheck(needle).trimmingCharacters(in: .whitespacesAndNewlines)
    if rawTarget.isEmpty { return [] }

    // Build canonical run list so ligatures/NFKC match across stream runs cleanly.
    var canonRuns: [TextRunOp] = []
    var fullJoined = ""
    for r in runs {
        let ct = canonicalForTextCheck(r.text)
        if ct.isEmpty { continue }
        if let last = canonRuns.last, last.font == r.font {
            canonRuns[canonRuns.count - 1] = TextRunOp(font: r.font, text: last.text + ct)
        } else {
            canonRuns.append(TextRunOp(font: r.font, text: ct))
        }
        fullJoined.append(ct)
    }

    func fontsInRange(_ startOff: Int, _ endOff: Int) -> [String] {
        var cursor = 0
        var matchedFonts: [String] = []
        for run in canonRuns {
            let next = cursor + run.text.count
            if next > startOff && cursor < endOff {
                if !matchedFonts.contains(run.font) {
                    matchedFonts.append(run.font)
                }
            }
            cursor = next
        }
        return matchedFonts
    }

    // Try exact canonical substring -> whitespace-collapsed -> whitespace-stripped (TJ -250 gaps).
    func normalizeWS(_ s: String, stripAll: Bool) -> (text: String, map: [Int]) {
        var out = ""
        var idxMap: [Int] = []
        var prevSpace = false
        for (i, ch) in s.enumerated() {
            if ch.isWhitespace || ch.isNewline {
                if !stripAll && !prevSpace {
                    out.append(" ")
                    idxMap.append(i)
                    prevSpace = true
                }
            } else {
                out.append(ch)
                idxMap.append(i)
                prevSpace = false
            }
        }
        return (out, idxMap)
    }

    var candidates: [RunMatchCandidate] = []
    var searchStart = fullJoined.startIndex
    while searchStart < fullJoined.endIndex,
          let range = fullJoined.range(of: rawTarget, range: searchStart..<fullJoined.endIndex) {
        let startOff = fullJoined.distance(from: fullJoined.startIndex, to: range.lowerBound)
        let endOff = fullJoined.distance(from: fullJoined.startIndex, to: range.upperBound)
        let fonts = fontsInRange(startOff, endOff)
        if !fonts.isEmpty {
            candidates.append(RunMatchCandidate(charRange: startOff..<endOff, fonts: fonts))
        }
        searchStart = range.upperBound
    }
    if !candidates.isEmpty { return candidates }

    for stripAll in [false, true] {
        let (normFull, normMap) = normalizeWS(fullJoined, stripAll: stripAll)
        let normTarget = normalizeWS(rawTarget, stripAll: stripAll).text
        if normTarget.isEmpty { continue }
        var s = normFull.startIndex
        while s < normFull.endIndex, let range = normFull.range(of: normTarget, range: s..<normFull.endIndex) {
            let cStart = normFull.distance(from: normFull.startIndex, to: range.lowerBound)
            let cEnd = normFull.distance(from: normFull.startIndex, to: range.upperBound)
            let origStart = normMap[cStart]
            let origEnd = normMap[cEnd - 1] + 1
            let fonts = fontsInRange(origStart, origEnd)
            if !fonts.isEmpty {
                candidates.append(RunMatchCandidate(charRange: origStart..<origEnd, fonts: fonts))
            }
            s = range.upperBound
        }
        if !candidates.isEmpty { return candidates }
    }
    return []
}

func resolveEditedFontResources(cgBefore: CGPDFPage?, cgAfter: CGPDFPage?, oldText: String, newText: String) -> (beforeRes: String?, afterResources: [String]) {
    let beforeRuns = cgBefore.map { scanPageContentStream($0).flatMap { $0 } } ?? []
    let afterRuns = cgAfter.map { scanPageContentStream($0).flatMap { $0 } } ?? []

    let beforeAll = findRunMatchCandidates(runs: beforeRuns, needle: oldText)
    let afterAll = findRunMatchCandidates(runs: afterRuns, needle: newText)

    // Flatten canonical characters with their active Tf font to isolate the edited diff window.
    func flattenCharFonts(_ runs: [TextRunOp]) -> [(ch: Character, font: String)] {
        var out: [(Character, String)] = []
        for r in runs {
            for ch in canonicalForTextCheck(r.text) {
                out.append((ch, r.font))
            }
        }
        return out
    }
    let bChars = flattenCharFonts(beforeRuns)
    let aChars = flattenCharFonts(afterRuns)
    var prefix = 0
    while prefix < bChars.count && prefix < aChars.count && bChars[prefix].ch == aChars[prefix].ch && bChars[prefix].font == aChars[prefix].font {
        prefix += 1
    }
    var suffix = 0
    while suffix < (bChars.count - prefix) && suffix < (aChars.count - prefix) {
        let bi = bChars.count - 1 - suffix
        let ai = aChars.count - 1 - suffix
        if bChars[bi].ch == aChars[ai].ch && bChars[bi].font == aChars[ai].font {
            suffix += 1
        } else {
            break
        }
    }
    let bDiffRange = prefix..<(bChars.count - suffix)
    let aDiffRange = prefix..<(aChars.count - suffix)

    // Expand slightly around the diff boundary in case a shared prefix/suffix character overlapped the edit.
    func overlapsDiff(_ cand: Range<Int>, _ diff: Range<Int>, margin: Int = 2) -> Bool {
        let lo = max(0, diff.lowerBound - margin)
        let hi = diff.upperBound + margin
        return cand.upperBound > lo && cand.lowerBound < hi
    }

    let beforeInDiff = beforeAll.filter { overlapsDiff($0.charRange, bDiffRange) }
    let afterInDiff = afterAll.filter { overlapsDiff($0.charRange, aDiffRange) }

    // If diff isolated both sides, prefer the occurrences inside the diff window.
    if let bHit = (beforeInDiff.count == 1 ? beforeInDiff.first : beforeInDiff.first) ?? beforeAll.first,
       let aHit = (afterInDiff.count == 1 ? afterInDiff.first : afterInDiff.first) ?? afterAll.first {
        // When old/new match identically elsewhere on the page (e.g. a whiteout leaving old behind
        // while adding new at the end), beforeInDiff might be empty while beforeAll.count == 1;
        // fallback cleanly still catches before=/F1, after=/F4!
        if !afterInDiff.isEmpty && !beforeInDiff.isEmpty {
            return (bHit.fonts.first, aHit.fonts)
        }
        if afterInDiff.isEmpty && afterAll.isEmpty {
            return (bHit.fonts.first, [])
        }
        if !afterInDiff.isEmpty && beforeAll.count == 1 {
            return (beforeAll[0].fonts.first, afterInDiff[0].fonts)
        }
        return (bHit.fonts.first, aHit.fonts)
    }
    return (beforeAll.first?.fonts.first, afterAll.first?.fonts ?? [])
}

// MARK: - fontcheck.py Runner

func runFontcheck(pdfPath: String, page1Based: Int) -> (fonts: [String: FontResourceMeta], error: String?) {
    let scriptURL = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
        .appendingPathComponent("scripts/fontcheck.py")
    let fallbackScript = URL(fileURLWithPath: CommandLine.arguments[0])
        .deletingLastPathComponent()
        .appendingPathComponent("fontcheck.py")
    let script = FileManager.default.fileExists(atPath: scriptURL.path) ? scriptURL.path : fallbackScript.path

    let proc = Process()
    proc.executableURL = URL(fileURLWithPath: "/usr/bin/python3")
    proc.arguments = ["-I", script, "--json", pdfPath]
    let outPipe = Pipe()
    let errPipe = Pipe()
    proc.standardOutput = outPipe
    proc.standardError = errPipe
    do {
        try proc.run()
    } catch {
        return ([:], "failed to launch python3 fontcheck.py: \(error)")
    }
    proc.waitUntilExit()
    let outData = outPipe.fileHandleForReading.readDataToEndOfFile()
    let errData = errPipe.fileHandleForReading.readDataToEndOfFile()
    if proc.terminationStatus != 0 {
        let errStr = String(data: errData, encoding: .utf8) ?? ""
        return ([:], "fontcheck.py exited \(proc.terminationStatus): \(errStr)")
    }
    guard let arr = try? JSONSerialization.jsonObject(with: outData) as? [[String: Any]],
          let first = arr.first,
          let pages = first["pages"] as? [[String: Any]] else {
        return ([:], "invalid JSON from fontcheck.py")
    }
    let pageObj = pages.first(where: { ($0["page"] as? Int) == page1Based })
    guard let fontList = pageObj?["fonts"] as? [[String: Any]] else {
        return ([:], "page \(page1Based) missing from fontcheck.py output")
    }
    var out: [String: FontResourceMeta] = [:]
    for f in fontList {
        guard let res = f["resource"] as? String else { continue }
        out[res] = FontResourceMeta(
            resource: res,
            baseFont: (f["base_font"] as? String) ?? "",
            subtype: (f["subtype"] as? String) ?? "",
            encoding: f["encoding"] as? String,
            embedded: (f["embedded"] as? Bool) ?? false,
            subset: (f["subset"] as? Bool) ?? false,
            toUnicode: (f["to_unicode"] as? Bool) ?? false
        )
    }
    return (out, nil)
}

// MARK: - Main

let args = CommandLine.arguments
if args.count != 6 {
    failUsage("usage: swift scripts/editcheck.swift <before.pdf> <after.pdf> <page_0_based> <old_text> <new_text>")
}

let beforePath = args[1]
let afterPath = args[2]
guard let pageIdx = Int(args[3]), pageIdx >= 0 else {
    failUsage("page must be a non-negative 0-based integer")
}
let oldText = args[4]
let newText = args[5]

guard let beforeDoc = PDFDocument(url: URL(fileURLWithPath: beforePath)) else {
    failUsage("could not open before.pdf at \(beforePath)")
}
guard let afterDoc = PDFDocument(url: URL(fileURLWithPath: afterPath)) else {
    failUsage("could not open after.pdf at \(afterPath)")
}
guard pageIdx < beforeDoc.pageCount, pageIdx < afterDoc.pageCount,
      let beforePage = beforeDoc.page(at: pageIdx),
      let afterPage = afterDoc.page(at: pageIdx) else {
    failUsage("page \(pageIdx) out of range (before=\(beforeDoc.pageCount), after=\(afterDoc.pageCount))")
}

// Check (a): text equivalence on edited page + unchanged other pages
let beforeNorm = normalizeText(beforePage.string ?? "")
let afterNorm = normalizeText(afterPage.string ?? "")
let oldNorm = normalizeText(oldText)
let newNorm = normalizeText(newText)

func remainderTokensMatch(bLeft: String, bRight: String, aLeft: String, aRight: String) -> Bool {
    // Allow at most a synthetic single boundary space at the edit seam (PDFKit inserts/drops a visual gap),
    // or PDFKit heuristic column/line reading-order permutation when the word multiset is identical.
    let bJoinedStrict = bLeft + bRight
    let aJoinedStrict = aLeft + aRight
    if bJoinedStrict == aJoinedStrict { return true }
    if bLeft.trimmingCharacters(in: .whitespacesAndNewlines) == aLeft.trimmingCharacters(in: .whitespacesAndNewlines)
        && bRight.trimmingCharacters(in: .whitespacesAndNewlines) == aRight.trimmingCharacters(in: .whitespacesAndNewlines) {
        return true
    }

    // Tokenize, gluing the cut-adjacent tokens if a mid-word edit introduced/removed a seam space
    // (e.g. "veri" + "cation." vs "veri" + " " + "cation.").
    func splitWords(_ s: String) -> [String] {
        s.split(whereSeparator: { $0.isWhitespace || $0.isNewline }).map(String.init)
    }
    func seamNormalizedTokens(left: String, right: String) -> [String] {
        var lw = splitWords(left)
        var rw = splitWords(right)
        let leftEndedMid = !(left.last?.isWhitespace ?? true) && !(left.last?.isNewline ?? true)
        let rightStartedMid = !(right.first?.isWhitespace ?? true) && !(right.first?.isNewline ?? true)
        if !lw.isEmpty && !rw.isEmpty && leftEndedMid && rightStartedMid {
            let glued = lw.removeLast() + rw.removeFirst()
            return lw + [glued] + rw
        }
        return lw + rw
    }

    let bStrict = seamNormalizedTokens(left: bLeft, right: bRight)
    let aStrict = seamNormalizedTokens(left: aLeft, right: aRight)
    if bStrict == aStrict || bStrict.sorted() == aStrict.sorted() {
        return true
    }
    // Also check if one side split at the seam (synthetic space added between span & neighbor,
    // e.g. left ended mid-word and PDFKit added a space before right):
    func boundaryGluedTokens(left: String, right: String) -> [String] {
        var lw = splitWords(left)
        var rw = splitWords(right)
        if let last = lw.last, let first = rw.first, !left.hasSuffix("\n"), !right.hasPrefix("\n") {
            lw.removeLast()
            rw.removeFirst()
            return lw + [last + first] + rw
        }
        return lw + rw
    }
    let bGlued = boundaryGluedTokens(left: bLeft, right: bRight)
    let aGlued = boundaryGluedTokens(left: aLeft, right: aRight)
    return bGlued == aGlued || bGlued.sorted() == aGlued.sorted()
}

let pageTextMatches: Bool
let checkAReason: String?
let beforeProj = buildCanonicalProjection(beforePage.string ?? "")
let afterProj = buildCanonicalProjection(afterPage.string ?? "")

// Exact fast path (preserves multi-occurrence replacement behavior)
var fastMatched = false
var sIdx = beforeProj.canon.startIndex
while sIdx < beforeProj.canon.endIndex,
      let r = beforeProj.canon.range(of: oldNorm, range: sIdx..<beforeProj.canon.endIndex) {
    let expected = beforeProj.canon.replacingCharacters(in: r, with: newNorm)
    if afterProj.canon == expected {
        fastMatched = true
        break
    }
    sIdx = r.upperBound
}

if fastMatched {
    pageTextMatches = true
    checkAReason = nil
} else {
    let oldUntracked = findCanonicalMatches(in: beforeProj, needle: oldText, allowTracked: false)
    let oldTracked = oldUntracked.isEmpty ? findCanonicalMatches(in: beforeProj, needle: oldText, allowTracked: true) : oldUntracked
    if oldTracked.isEmpty {
        pageTextMatches = false
        checkAReason = "old text not found in before.pdf page \(pageIdx)"
    } else {
        let oldNeededTracked = oldUntracked.isEmpty
        let newMatches = findCanonicalMatches(in: afterProj, needle: newText, allowTracked: oldNeededTracked)
        var matchedRemainder = false
        let bChars = Array(beforeProj.canon)
        let aChars = Array(afterProj.canon)
        outer: for bm in oldTracked {
            let bLeft = String(bChars[..<bm.canonRange.lowerBound])
            let bRight = String(bChars[bm.canonRange.upperBound...])
            for am in newMatches {
                let aLeft = String(aChars[..<am.canonRange.lowerBound])
                let aRight = String(aChars[am.canonRange.upperBound...])
                if remainderTokensMatch(bLeft: bLeft, bRight: bRight, aLeft: aLeft, aRight: aRight) {
                    matchedRemainder = true
                    break outer
                }
            }
        }
        pageTextMatches = matchedRemainder
        checkAReason = matchedRemainder ? nil : "after page text differs from expected replacement"
    }
}

var mismatchedPages: [Int] = []
if beforeDoc.pageCount == afterDoc.pageCount {
    for p in 0..<beforeDoc.pageCount where p != pageIdx {
        let bt = normalizeText(beforeDoc.page(at: p)?.string ?? "")
        let at = normalizeText(afterDoc.page(at: p)?.string ?? "")
        if bt != at {
            mismatchedPages.append(p)
        }
    }
}
let otherPagesUnchanged = (beforeDoc.pageCount == afterDoc.pageCount) && mismatchedPages.isEmpty
let checkA = CheckA(
    passed: pageTextMatches && otherPagesUnchanged,
    pageCountBefore: beforeDoc.pageCount,
    pageCountAfter: afterDoc.pageCount,
    pageTextMatches: pageTextMatches,
    otherPagesUnchanged: otherPagesUnchanged,
    mismatchedPages: mismatchedPages,
    reason: checkAReason ?? (otherPagesUnchanged ? nil : "other pages text changed: \(mismatchedPages)")
)

// Render both pages at 2x
guard let beforeBmp = renderPage2x(beforePage), let afterBmp = renderPage2x(afterPage) else {
    failUsage("failed to render page \(pageIdx) at 2x")
}

let oldCandidates = findAllSelectionBounds(doc: beforeDoc, page: beforePage, text: oldText)
let newCandidates = findAllSelectionBounds(doc: afterDoc, page: afterPage, text: newText)
var oldMatch = oldCandidates.first
var newMatch = newCandidates.first
if !oldCandidates.isEmpty && !newCandidates.isEmpty && (oldCandidates.count > 1 || newCandidates.count > 1) {
    var bestDist = CGFloat.greatestFiniteMagnitude
    for om in oldCandidates {
        for nm in newCandidates {
            let dx = om.bounds.minX - nm.bounds.minX
            let dy = om.bounds.midY - nm.bounds.midY
            let dist = dy * dy * 16.0 + dx * dx
            if dist < bestDist {
                bestDist = dist
                oldMatch = om
                newMatch = nm
            }
        }
    }
}

// Check (b): pixel diff outside union bbox of old & new lines
let checkB: CheckB
if beforeBmp.width != afterBmp.width || beforeBmp.height != afterBmp.height {
    checkB = CheckB(
        passed: false,
        unionBboxDisplayed: [],
        changedPixelsOutside: -1,
        totalPixelsOutside: 0,
        outsideDiffRatio: 1.0,
        reason: "page dimensions changed between before and after"
    )
} else if let oldM = oldMatch, let newM = newMatch {
    let unionRaw = oldM.bounds.union(newM.bounds)
    let unionDisp = unionRaw.applying(beforeBmp.transformToDisplayed)
    let excl = pdfRectToPixelBox(unionRaw, bitmap: beforeBmp, padPts: 2.5)

    var changedOutside = 0
    var totalOutside = 0
    let w = beforeBmp.width
    let h = beforeBmp.height
    let threshold = 10
    for y in 0..<h {
        let inY = (y >= excl.y0 && y < excl.y1)
        for x in 0..<w {
            if inY && x >= excl.x0 && x < excl.x1 {
                continue
            }
            totalOutside += 1
            let idx = (y * w + x) * 4
            let dr = abs(Int(beforeBmp.rgba[idx]) - Int(afterBmp.rgba[idx]))
            let dg = abs(Int(beforeBmp.rgba[idx + 1]) - Int(afterBmp.rgba[idx + 1]))
            let db = abs(Int(beforeBmp.rgba[idx + 2]) - Int(afterBmp.rgba[idx + 2]))
            if max(dr, max(dg, db)) > threshold {
                changedOutside += 1
            }
        }
    }
    let ratio = totalOutside > 0 ? Double(changedOutside) / Double(totalOutside) : 0.0
    // Allow tiny AA noise (<= 0.0001 of page, max 12 pixels)
    let ok = changedOutside <= 12 && ratio <= 0.0001
    checkB = CheckB(
        passed: ok,
        unionBboxDisplayed: [
            Double(unionDisp.minX), Double(unionDisp.minY),
            Double(unionDisp.width), Double(unionDisp.height),
        ],
        changedPixelsOutside: changedOutside,
        totalPixelsOutside: totalOutside,
        outsideDiffRatio: ratio,
        reason: ok ? nil : "\(changedOutside) pixels changed outside edited span union bbox"
    )
} else {
    checkB = CheckB(
        passed: false,
        unionBboxDisplayed: [],
        changedPixelsOutside: -1,
        totalPixelsOutside: 0,
        outsideDiffRatio: 1.0,
        reason: "could not locate PDFSelection for old or new text"
    )
}

// Check (c): ink columns per glyph advance for every non-space char inside new line bbox
let checkC: CheckC
if let newM = newMatch {
    let selRange = newM.selection.range(at: 0, on: afterPage)
    let pageString = (afterPage.string ?? "") as NSString
    let horizontalText = (afterPage.rotation % 180) == 0

    var perChar: [CharInkReport] = []
    var emptyChars: [String] = []
    var minCols = Int.max
    var nonSpaceCount = 0

    if selRange.location != NSNotFound && selRange.length > 0 {
        for offset in 0..<selRange.length {
            let charIdx = selRange.location + offset
            let ch = pageString.substring(with: NSRange(location: charIdx, length: 1))
            if ch.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                continue
            }
            nonSpaceCount += 1
            let selRect = afterPage.selection(for: NSRange(location: charIdx, length: 1))?.bounds(for: afterPage)
            let charBoundsRect = afterPage.characterBounds(at: charIdx)
            var rawCharRect: CGRect
            if let sr = selRect, !sr.isEmpty, sr.width >= 0.5, sr.height >= 0.5 {
                rawCharRect = sr
            } else if !charBoundsRect.isEmpty, charBoundsRect.width >= 0.75, charBoundsRect.height >= 0.75 {
                rawCharRect = charBoundsRect
            } else {
                // Degenerate / collapsed char selection (common on 90/270-deg rotated pages or tight ligature splits):
                // interpolate glyph slot between previous char end and next char start along baseline.
                let lineBox = newM.bounds
                var slotMinX = charBoundsRect.isEmpty ? (selRect?.minX ?? lineBox.minX) : charBoundsRect.minX
                var slotMaxX = charBoundsRect.isEmpty ? (selRect?.maxX ?? lineBox.maxX) : charBoundsRect.maxX
                if charIdx > 0 {
                    let prevSel = afterPage.selection(for: NSRange(location: charIdx - 1, length: 1))?.bounds(for: afterPage)
                    if let ps = prevSel, !ps.isEmpty {
                        slotMinX = min(slotMinX, ps.maxX)
                    }
                }
                if charIdx + 1 < pageString.length {
                    let nextCb = afterPage.characterBounds(at: charIdx + 1)
                    if !nextCb.isEmpty {
                        slotMaxX = max(slotMaxX, nextCb.minX)
                    }
                }
                if slotMaxX - slotMinX < 0.75 {
                    slotMinX = min(lineBox.maxX, max(lineBox.minX, slotMinX - 1.5))
                    slotMaxX = max(lineBox.minX, min(lineBox.maxX, slotMaxX + 1.5))
                }
                rawCharRect = CGRect(
                    x: slotMinX,
                    y: lineBox.minY,
                    width: max(0.5, slotMaxX - slotMinX),
                    height: max(1.0, lineBox.height)
                )
            }
            let tinyOrRotated = (afterPage.rotation % 180) != 0 || min(rawCharRect.width, rawCharRect.height) < 2.0
            let box = pdfRectToPixelBox(rawCharRect, bitmap: afterBmp, padPts: tinyOrRotated ? 0.5 : 0.0)

            var inkCols = 0
            var inkPx = 0
            if box.x1 > box.x0 && box.y1 > box.y0 {
                if horizontalText {
                    for x in box.x0..<box.x1 {
                        var colHasInk = false
                        for y in box.y0..<box.y1 {
                            let idx = (y * afterBmp.width + x) * 4
                            if min(afterBmp.rgba[idx], min(afterBmp.rgba[idx + 1], afterBmp.rgba[idx + 2])) < 245 {
                                colHasInk = true
                                inkPx += 1
                            }
                        }
                        if colHasInk { inkCols += 1 }
                    }
                } else {
                    for y in box.y0..<box.y1 {
                        var rowHasInk = false
                        for x in box.x0..<box.x1 {
                            let idx = (y * afterBmp.width + x) * 4
                            if min(afterBmp.rgba[idx], min(afterBmp.rgba[idx + 1], afterBmp.rgba[idx + 2])) < 245 {
                                rowHasInk = true
                                inkPx += 1
                            }
                        }
                        if rowHasInk { inkCols += 1 }
                    }
                }
            }
            minCols = min(minCols, inkCols)
            if inkCols == 0 {
                emptyChars.append(ch)
            }
            let dispRect = rawCharRect.applying(afterBmp.transformToDisplayed)
            perChar.append(CharInkReport(
                char: ch,
                x: Double(dispRect.minX),
                y: Double(dispRect.minY),
                width: Double(dispRect.width),
                height: Double(dispRect.height),
                inkColumns: inkCols,
                inkPixels: inkPx
            ))
        }
    }

    let ok = nonSpaceCount > 0 && emptyChars.isEmpty
    checkC = CheckC(
        passed: ok,
        nonSpaceChars: nonSpaceCount,
        emptyBoxChars: emptyChars,
        minInkColumns: nonSpaceCount > 0 ? minCols : 0,
        perChar: perChar,
        reason: nonSpaceCount == 0
            ? "no non-space characters in new text selection"
            : (emptyChars.isEmpty ? nil : "missing ink for characters: \(emptyChars)")
    )
} else {
    checkC = CheckC(
        passed: false,
        nonSpaceChars: 0,
        emptyBoxChars: [],
        minInkColumns: 0,
        perChar: [],
        reason: "new text selection not found on after page"
    )
}

// Check (d): fontcheck.py + content stream Tf check
let fcBefore = runFontcheck(pdfPath: beforePath, page1Based: pageIdx + 1)
let fcAfter = runFontcheck(pdfPath: afterPath, page1Based: pageIdx + 1)
let fcError = fcBefore.error ?? fcAfter.error

let cgBeforeDoc = CGPDFDocument(URL(fileURLWithPath: beforePath) as CFURL)
let cgAfterDoc = CGPDFDocument(URL(fileURLWithPath: afterPath) as CFURL)
let cgBeforePage = cgBeforeDoc?.page(at: pageIdx + 1)
let cgAfterPage = cgAfterDoc?.page(at: pageIdx + 1)
let resolvedFonts = resolveEditedFontResources(cgBefore: cgBeforePage, cgAfter: cgAfterPage, oldText: oldText, newText: newText)
let beforeRes: String? = resolvedFonts.beforeRes
let afterResources: [String] = resolvedFonts.afterResources

let afterPrimary = afterResources.count == 1 ? afterResources.first : afterResources.first
let sameResource = (beforeRes != nil) && (afterResources == [beforeRes!])
let beforeMeta = beforeRes.flatMap { fcBefore.fonts[$0] }
let afterMeta = afterPrimary.flatMap { fcAfter.fonts[$0] }

let checkDOk = (fcError == nil) && sameResource
let checkDReason: String?
if let fcError {
    checkDReason = fcError
} else if beforeRes == nil {
    checkDReason = "could not find old text in before.pdf content stream"
} else if afterResources.isEmpty {
    checkDReason = "new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)"
} else if afterResources.count > 1 {
    checkDReason = "new text was split across multiple font resources: \(afterResources)"
} else if !sameResource {
    checkDReason = "font resource changed from /\(beforeRes!) to /\(afterPrimary!)"
} else {
    checkDReason = nil
}

let checkD = CheckD(
    passed: checkDOk,
    beforeFontResource: beforeRes,
    afterFontResource: afterPrimary,
    afterFontResourcesAll: afterResources,
    sameFontResource: sameResource,
    beforeFontMeta: beforeMeta,
    afterFontMeta: afterMeta,
    fontcheckError: fcError,
    reason: checkDReason
)

let report = EditCheckReport(
    passed: checkA.passed && checkB.passed && checkC.passed && checkD.passed,
    beforePdf: beforePath,
    afterPdf: afterPath,
    page: pageIdx,
    oldText: oldText,
    newText: newText,
    checkA: checkA,
    checkB: checkB,
    checkC: checkC,
    checkD: checkD
)
emitJSONAndExit(report)