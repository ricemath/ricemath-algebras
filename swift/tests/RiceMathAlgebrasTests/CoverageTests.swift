import XCTest

/// Names in the C headers must have a wrapper call or a reason line.
final class CoverageTests: XCTestCase {
    func testHeaderFunctionsAreWrappedOrExplained() throws {
        let root = repoRoot()
        let headers = [
            "capi/include/ricemath_algebras.h",
            "capi/include/ricemath_algebras_exact.h",
            "capi/include/ricemath_algebras_octonion.h",
        ]
        var names: [String] = []
        for rel in headers {
            let text = try readText(root.appendingPathComponent(rel))
            names.append(contentsOf: headerFunctions(text))
        }
        if names.isEmpty {
            XCTFail("the C headers list no function")
            return
        }
        let functions = try readText(
            root.appendingPathComponent("swift/Sources/RiceMathAlgebras/Functions.swift")
        )
        let support = try readText(
            root.appendingPathComponent("swift/Sources/RiceMathAlgebras/Support.swift")
        )
        let wrapper = functions + support
        let tsv = root.appendingPathComponent("swift/not-in-this-package.tsv")
        if !FileManager.default.fileExists(atPath: tsv.path) {
            XCTFail("swift/not-in-this-package.tsv is missing")
            return
        }
        let explained = reasonLines(try readText(tsv))
        var missing: [String] = []
        for name in names where !wrapper.contains(name + "(") && explained[name] == nil {
            missing.append(name)
        }
        if !missing.isEmpty {
            XCTFail(
                missing.joined(separator: ", ")
                    + " has no Swift call and no line in not-in-this-package.tsv"
            )
        }
    }
}

func repoRoot() -> URL {
    var url = URL(fileURLWithPath: #filePath)
    for _ in 0 ..< 4 {
        url.deleteLastPathComponent()
    }
    return url
}

func readText(_ url: URL) throws -> String {
    try String(contentsOf: url, encoding: .utf8)
}

func headerFunctions(_ text: String) -> [String] {
    let pattern = "(?:int32_t|const char \\*)\\s*(rm_algebras_[A-Za-z0-9_]+)\\s*\\("
    guard let regex = try? NSRegularExpression(pattern: pattern) else {
        return []
    }
    let range = NSRange(text.startIndex..., in: text)
    return regex.matches(in: text, range: range).compactMap { found in
        guard let span = Range(found.range(at: 1), in: text) else {
            return nil
        }
        return String(text[span])
    }
}

func reasonLines(_ text: String) -> [String: String] {
    var found: [String: String] = [:]
    for raw in text.split(separator: "\n", omittingEmptySubsequences: false) {
        let line = String(raw)
        if line.isEmpty || line.hasPrefix("#") {
            continue
        }
        let bits = line.split(separator: "\t", maxSplits: 1).map(String.init)
        if bits.count == 2 {
            found[bits[0]] = bits[1]
        }
    }
    return found
}
