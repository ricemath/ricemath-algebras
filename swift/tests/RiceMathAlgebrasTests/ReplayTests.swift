import XCTest
import RiceMathAlgebras

/// Replays the Java fixture files at the tolerance written in each file.
final class ReplayTests: XCTestCase {
    func testValuesMatchTheJavaTolerance() throws {
        let root = repoRoot()
        let files = ["tests/fixtures/values.tsv", "tests/fixtures/values_f32.tsv"]
        var seen: [String: Int] = [:]
        for rel in files {
            let text = try readText(root.appendingPathComponent(rel))
            let eps = try epsilon(text)
            let wide = rel.hasSuffix("values.tsv")
            for line in text.split(separator: "\n", omittingEmptySubsequences: false) {
                let raw = String(line)
                if raw.isEmpty || raw.hasPrefix("#") || raw.hasPrefix("function\t") {
                    continue
                }
                let fields = raw.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
                if fields.count < 8 {
                    XCTFail("short row \(raw)")
                    return
                }
                let name = fields[0]
                seen[name, default: 0] += 1
                let id = name + "/" + fields[1]
                let sig = signatureBytes(fields[2])
                let part = vectorParts(fields[3])
                if wide {
                    try checkRow(id: id, name: name, sig: sig, part: part, fields: fields, eps: eps) {
                        try replayDouble(name, sig, part)
                    }
                } else {
                    try checkRow(id: id, name: name, sig: sig, part: part, fields: fields, eps: eps) {
                        try replayFloat(name, sig, part)
                    }
                }
            }
        }
        for name in [
            "mul", "conj", "norm", "inverse", "exp", "ln", "powf", "dual_sin", "dual_powf",
            "split_polar", "split_quaternion_kind",
        ] where seen[name, default: 0] == 0 {
            XCTFail("the fixture has no row of \(name)")
        }
        let replayed = Set(seen.keys.map(camel))
        let source = try readText(
            root.appendingPathComponent("swift/Sources/RiceMathAlgebras/Functions.swift")
        )
        var told: Set<String> = []
        for name in publicFunctions(source) where !replayed.contains(name) && told.insert(name).inserted {
            print("no replay data: \(name): the fixture files have no row for this function")
        }
    }
}

private struct ReplayGap: Error {
    let name: String
}

private func checkRow(
    id: String,
    name: String,
    sig: [Int8],
    part: [[Double]],
    fields: [String],
    eps: Double,
    call: () throws -> [Double]
) throws {
    _ = name
    _ = sig
    _ = part
    do {
        let got = try call()
        if fields[4] != "-" {
            XCTFail("\(id): expected \(fields[4]) but the call returned a value")
            return
        }
        let want = nums(fields[5])
        let scale = nums(fields[6])
        guard let k = Double(fields[7]) else {
            XCTFail("\(id): the tolerance factor is not a number")
            return
        }
        if got.count != want.count {
            XCTFail("\(id): length \(got.count) not \(want.count)")
            return
        }
        for i in 0 ..< got.count {
            let bound = k * eps * scale[i]
            if abs(got[i] - want[i]) > bound {
                XCTFail("\(id)[\(i)]: \(got[i]) not \(want[i])")
                return
            }
        }
    } catch let error as AlgebraError {
        if fields[4] == "-" {
            XCTFail("\(id): unexpected \(error.message)")
            return
        }
        let (kind, field) = expectedError(fields[4])
        if error.kind != kind {
            XCTFail("\(id): expected \(fields[4]) got \(error.kind)")
            return
        }
        if let field, error.field != field {
            XCTFail("\(id): field \(error.field) not \(field)")
        }
    } catch is ReplayGap {
        XCTFail("\(id): \(name) has no Swift call")
    }
}

private func replayDouble(_ name: String, _ sig: [Int8], _ part: [[Double]]) throws -> [Double] {
    switch name {
    case "mul":
        return try mul(sig, part[0], part[1])
    case "conj":
        return try conj(sig, part[0])
    case "norm":
        return [try norm(sig, part[0])]
    case "commutator":
        return try commutator(sig, part[0], part[1])
    case "associator":
        return try associator(sig, part[0], part[1], part[2])
    case "inverse":
        return try inverse(sig, part[0])
    case "div_right":
        return try divRight(sig, part[0], part[1])
    case "div_left":
        return try divLeft(sig, part[0], part[1])
    case "exp":
        return try exp(sig, part[0])
    case "ln":
        return try ln(sig, part[0])
    case "powf":
        return try powf(sig, part[0], part[1][0])
    case "split_polar":
        return try splitPolar(part[0])
    case "split_from_polar":
        return try splitFromPolar(part[0][0], part[1][0])
    case "from_null_basis":
        return try fromNullBasis(part[0])
    case "to_null_basis":
        return try toNullBasis(part[0])
    case "split_quaternion_to_matrix":
        return try splitQuaternionToMatrix(part[0])
    case "split_quaternion_from_matrix":
        return try splitQuaternionFromMatrix(part[0])
    case "split_quaternion_kind":
        return [Double(try splitQuaternionKind(part[0]))]
    case "dual_sin":
        return try dualSin(part[0])
    case "dual_cos":
        return try dualCos(part[0])
    case "dual_tan":
        return try dualTan(part[0])
    case "dual_sinh":
        return try dualSinh(part[0])
    case "dual_cosh":
        return try dualCosh(part[0])
    case "dual_tanh":
        return try dualTanh(part[0])
    case "dual_atan":
        return try dualAtan(part[0])
    case "dual_sqrt":
        return try dualSqrt(part[0])
    case "dual_powf":
        return try dualPowf(part[0], part[1][0])
    default:
        throw ReplayGap(name: name)
    }
}

private func replayFloat(_ name: String, _ sig: [Int8], _ part: [[Double]]) throws -> [Double] {
    let item = part.map { row in row.map { Float($0) } }
    switch name {
    case "mul":
        return try asDoubles(mul(sig, item[0], item[1]))
    case "conj":
        return try asDoubles(conj(sig, item[0]))
    case "norm":
        return [Double(try norm(sig, item[0]))]
    case "commutator":
        return try asDoubles(commutator(sig, item[0], item[1]))
    case "associator":
        return try asDoubles(associator(sig, item[0], item[1], item[2]))
    case "inverse":
        return try asDoubles(inverse(sig, item[0]))
    case "div_right":
        return try asDoubles(divRight(sig, item[0], item[1]))
    case "div_left":
        return try asDoubles(divLeft(sig, item[0], item[1]))
    case "exp":
        return try asDoubles(exp(sig, item[0]))
    case "ln":
        return try asDoubles(ln(sig, item[0]))
    case "powf":
        return try asDoubles(powf(sig, item[0], item[1][0]))
    case "split_polar":
        return try asDoubles(splitPolar(item[0]))
    case "split_from_polar":
        return try asDoubles(splitFromPolar(item[0][0], item[1][0]))
    case "from_null_basis":
        return try asDoubles(fromNullBasis(item[0]))
    case "to_null_basis":
        return try asDoubles(toNullBasis(item[0]))
    case "split_quaternion_to_matrix":
        return try asDoubles(splitQuaternionToMatrix(item[0]))
    case "split_quaternion_from_matrix":
        return try asDoubles(splitQuaternionFromMatrix(item[0]))
    case "split_quaternion_kind":
        return [Double(try splitQuaternionKind(item[0]))]
    case "dual_sin":
        return try asDoubles(dualSin(item[0]))
    case "dual_cos":
        return try asDoubles(dualCos(item[0]))
    case "dual_tan":
        return try asDoubles(dualTan(item[0]))
    case "dual_sinh":
        return try asDoubles(dualSinh(item[0]))
    case "dual_cosh":
        return try asDoubles(dualCosh(item[0]))
    case "dual_tanh":
        return try asDoubles(dualTanh(item[0]))
    case "dual_atan":
        return try asDoubles(dualAtan(item[0]))
    case "dual_sqrt":
        return try asDoubles(dualSqrt(item[0]))
    case "dual_powf":
        return try asDoubles(dualPowf(item[0], item[1][0]))
    default:
        throw ReplayGap(name: name)
    }
}

private func asDoubles(_ values: [Float]) -> [Double] {
    values.map { Double($0) }
}

private func num(_ text: String) -> Double {
    switch text {
    case "inf":
        Double.infinity
    case "-inf":
        -Double.infinity
    case "nan":
        Double.nan
    default:
        Double(text) ?? Double.nan
    }
}

private func nums(_ text: String) -> [Double] {
    if text == "-" {
        return []
    }
    return text.split(separator: ";", omittingEmptySubsequences: false).map { num(String($0)) }
}

private func vectorParts(_ text: String) -> [[Double]] {
    if text == "-" {
        return [[]]
    }
    return text.split(separator: "|", omittingEmptySubsequences: false).map { nums(String($0)) }
}

private func signatureBytes(_ text: String) -> [Int8] {
    guard let colon = text.firstIndex(of: ":") else {
        return []
    }
    let gammas = text[text.index(after: colon)...]
    if gammas.isEmpty {
        return []
    }
    return gammas.split(separator: ",").compactMap { Int8($0) }
}

private func expectedError(_ text: String) -> (ErrorKind, String?) {
    let bits = text.split(separator: ":", maxSplits: 1).map(String.init)
    let kind: ErrorKind = bits[0] == "NoValue" ? .noValue : .invalidInput
    let field = bits.count > 1 ? bits[1] : nil
    return (kind, field)
}

private func epsilon(_ text: String) throws -> Double {
    guard let mark = text.range(of: "eps = ") else {
        throw ReplayGap(name: "eps")
    }
    let token = text[mark.upperBound...].prefix { ch in
        ch.isNumber || ch == "." || ch == "e" || ch == "E" || ch == "+" || ch == "-"
    }
    guard let value = Double(token) else {
        throw ReplayGap(name: "eps")
    }
    return value
}

private func camel(_ name: String) -> String {
    var out = ""
    var upper = false
    for ch in name {
        if ch == "_" {
            upper = true
        } else if upper {
            out.append(contentsOf: ch.uppercased())
            upper = false
        } else {
            out.append(ch)
        }
    }
    return out
}

private func publicFunctions(_ text: String) -> [String] {
    var names: [String] = []
    for raw in text.split(separator: "\n") {
        let line = String(raw)
        guard line.hasPrefix("public func ") else {
            continue
        }
        let rest = line.dropFirst("public func ".count)
        let name = rest.prefix { $0 != "(" && $0 != "<" }
        if !name.isEmpty {
            names.append(String(name))
        }
    }
    return names
}
