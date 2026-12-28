// DO NOT EDIT. tools/gen_swift.py writes this file.
// Generated from the C headers of ricemath-algebras.
import CRiceMathAlgebras

import Foundation


/// The kind of a failure from the C library.
public enum ErrorKind: Int32, Equatable, Sendable, CustomStringConvertible {
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknown = 5

    /// Build a kind from a C return code.
    public static func from(code: Int32) -> ErrorKind {
        ErrorKind(rawValue: code & 255) ?? .unknown
    }

    /// Return the short name of the kind.
    public var description: String {
        switch self {
        case .invalidInput: "invalidInput"
        case .noValue: "noValue"
        case .nullPointer: "nullPointer"
        case .panic: "panic"
        case .unknown: "unknown"
        }
    }
}

/// A failure from the C library. Read `kind`, then `field` and `reason`.
public struct AlgebraError: Error, Equatable, Sendable, CustomStringConvertible {
    public var kind: ErrorKind
    public var position: Int
    public var field: String
    public var reason: String
    public var expected: UInt64?
    public var found: UInt64?
    public var index: UInt64?
    public var expectedValue: Double?
    public var foundValue: Double?

    /// Return `kind: reason`, or only the kind when the reason is empty.
    public var message: String {
        reason.isEmpty ? String(describing: kind) : "\(kind): \(reason)"
    }

    /// Return the same text as `message`.
    public var description: String { message }

    init(
        kind: ErrorKind, position: Int, field: String, reason: String,
        expected: UInt64?, found: UInt64?, index: UInt64?,
        expectedValue: Double?, foundValue: Double?
    ) {
        self.kind = kind
        self.position = position
        self.field = field
        self.reason = reason
        self.expected = expected
        self.found = found
        self.index = index
        self.expectedValue = expectedValue
        self.foundValue = foundValue
    }

    /// Throw when the C call failed.
    static func throwIfNeeded(_ code: Int32, _ detail: RmAlgebrasErrorDetail) throws {
        if code != 0 {
            throw AlgebraError(code: code, detail: detail)
        }
    }

    /// Build an invalid-input error. `expected` and `found` are lengths when set.
    static func invalid(
        _ field: String, _ position: Int, _ reason: String,
        expected: UInt64? = nil, found: UInt64? = nil
    ) -> AlgebraError {
        AlgebraError(
            kind: .invalidInput, position: position, field: field, reason: reason,
            expected: expected, found: found, index: nil,
            expectedValue: nil, foundValue: nil)
    }

    /// Build the error for a float result that is not finite.
    static func notFinite() -> AlgebraError {
        AlgebraError(
            kind: .noValue, position: -1, field: "", reason: "a float result is not finite",
            expected: nil, found: nil, index: nil, expectedValue: nil, foundValue: nil)
    }

    init(code: Int32, detail: RmAlgebrasErrorDetail) {
        kind = ErrorKind.from(code: code)
        position = Int(code >> 8) - 1
        field = bytesText(detail.field)
        reason = bytesText(detail.reason)
        let mark = detail.set
        expected = (mark & 1) != 0 ? detail.expected : nil
        found = (mark & 2) != 0 ? detail.found : nil
        index = (mark & 4) != 0 ? detail.index : nil
        expectedValue = (mark & 8) != 0 ? detail.expected_value : nil
        foundValue = (mark & 16) != 0 ? detail.found_value : nil
    }
}

/// The sign and the index of a basis product.
public struct BasisProduct: Sendable, Equatable {
    public var sign: Int8
    public var index: Int
    /// Store a sign and an index.
    public init(sign: Int8, index: Int) {
        self.sign = sign
        self.index = index
    }
}

/// A quotient and a remainder of an integral division.
public struct DivRem: Sendable, Equatable {
    public var quotient: [Int64]
    public var remainder: [Int64]
    /// Store both parts of a division with remainder.
    public init(quotient: [Int64], remainder: [Int64]) {
        self.quotient = quotient
        self.remainder = remainder
    }
}

/// The element count and the plane count of the two-term zero divisors.
public struct ElementPlaneCount: Sendable, Equatable {
    public var elements: Int
    public var planes: Int
    /// Store both counts.
    public init(elements: Int, planes: Int) {
        self.elements = elements
        self.planes = planes
    }
}

/// The next bracketing of a product, and whether another one follows.
public struct NextBracketing: Sendable, Equatable {
    public var word: [Int32]
    public var more: Bool
    /// Store the word and the flag.
    public init(word: [Int32], more: Bool) {
        self.word = word
        self.more = more
    }
}

/// An exact fraction stored as two 128-bit parts. Each part is a high and a low word.
public struct Ratio: Sendable, Equatable {
    public var numeratorHigh: Int64
    public var numeratorLow: UInt64
    public var denominatorHigh: Int64
    public var denominatorLow: UInt64
    /// Store the four words of a fraction.
    public init(
        numeratorHigh: Int64, numeratorLow: UInt64,
        denominatorHigh: Int64, denominatorLow: UInt64
    ) {
        self.numeratorHigh = numeratorHigh
        self.numeratorLow = numeratorLow
        self.denominatorHigh = denominatorHigh
        self.denominatorLow = denominatorLow
    }
}

/// A closed interval of two finite doubles.
public struct Interval: Sendable, Equatable {
    public var lo: Double
    public var hi: Double
    /// Store the two ends.
    public init(lo: Double, hi: Double) {
        self.lo = lo
        self.hi = hi
    }
}

/// The note that goes with every standard deviation from this package.
public let uncertaintyNote =
    "The standard deviation is one sigma. It is not a sure bound. " +
    "The first derivative leaves out a small second-order term."

/// A value, its covariance, the standard deviations, and the note.
public struct UncertainResult: Sendable, Equatable {
    public var value: [Double]
    public var covariance: [Double]
    public var standardDeviations: [Double]
    public var note: String
    /// Store a value and a covariance, and fill the standard deviations.
    public init(value: [Double], covariance: [Double]) {
        self.value = value
        self.covariance = covariance
        self.standardDeviations = RiceMathAlgebras.standardDeviations(
            covariance, valueCount: value.count)
        self.note = uncertaintyNote
    }
}

/// Turn a covariance into one standard deviation per diagonal entry.
public func standardDeviations(_ covariance: [Double], valueCount: Int) -> [Double] {
    let count = deviationCount(covariance, valueCount)
    var out: [Double] = []
    var index = 0
    while index < count {
        let slot = index * count + index
        let cell = slot < covariance.count ? covariance[slot] : 0
        out.append(cell > 0 ? cell.squareRoot() : 0)
        index += 1
    }
    return out
}

func deviationCount(_ covariance: [Double], _ valueCount: Int) -> Int {
    if covariance.count == valueCount * valueCount {
        return valueCount
    }
    var count = 0
    while count * count < covariance.count {
        count += 1
    }
    if count * count == covariance.count {
        return count
    }
    return 0
}

func bytesText<T>(_ value: T) -> String {
    withUnsafePointer(to: value) { pointer in
        pointer.withMemoryRebound(to: CChar.self, capacity: MemoryLayout<T>.size) {
            String(cString: $0)
        }
    }
}

func floatValues(_ values: [Double]) throws -> [Float] {
    let out = values.map { Float($0) }
    if out.contains(where: { !$0.isFinite }) {
        throw AlgebraError.notFinite()
    }
    return out
}

func floatValue(_ value: Double) throws -> Float {
    let out = Float(value)
    if !out.isFinite {
        throw AlgebraError.notFinite()
    }
    return out
}

func storeWide(_ high: Int64, _ low: UInt64, _ raw: UnsafeMutableRawPointer) {
    raw.storeBytes(of: low, as: UInt64.self)
    raw.advanced(by: 8).storeBytes(of: high, as: Int64.self)
}

func loadWide(_ raw: UnsafeRawPointer) -> (Int64, UInt64) {
    let low = raw.load(as: UInt64.self)
    let high = raw.advanced(by: 8).load(as: Int64.self)
    return (high, low)
}

func writeRatio(_ value: Ratio, _ raw: UnsafeMutableRawPointer) {
    storeWide(value.numeratorHigh, value.numeratorLow, raw)
    storeWide(value.denominatorHigh, value.denominatorLow, raw.advanced(by: 16))
}

func readRatio(_ raw: UnsafeRawPointer) -> Ratio {
    let num = loadWide(raw)
    let den = loadWide(raw.advanced(by: 16))
    return Ratio(
        numeratorHigh: num.0, numeratorLow: num.1,
        denominatorHigh: den.0, denominatorLow: den.1)
}

func needCount(_ count: Int, _ name: String, _ position: Int) throws {
    if count < 0 {
        throw AlgebraError.invalid(name, position, "the length is negative")
    }
}

final class CallbackBox {
    let width: Int
    var rows: [[Int64]] = []
    init(width: Int) { self.width = width }
}

func elementCallback(_ element: UnsafePointer<Int64>?, _ ctx: UnsafeMutableRawPointer?) {
    guard let element, let ctx else { return }
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx).takeUnretainedValue()
    box.rows.append(Array(UnsafeBufferPointer(start: element, count: box.width)))
}

func fillRatios(_ values: [Ratio], _ raw: inout [RmAlgebrasRatio]) {
    raw.withUnsafeMutableBufferPointer { pointer in
        guard let base = pointer.baseAddress else { return }
        var index = 0
        while index < values.count && index < pointer.count {
            writeRatio(values[index], UnsafeMutableRawPointer(base.advanced(by: index)))
            index += 1
        }
    }
}

func takeRatios(_ raw: [RmAlgebrasRatio], _ count: Int) -> [Ratio] {
    raw.withUnsafeBufferPointer { pointer in
        guard let base = pointer.baseAddress else { return [] }
        var out: [Ratio] = []
        var index = 0
        let limit = min(count, pointer.count)
        while index < limit {
            out.append(readRatio(UnsafeRawPointer(base.advanced(by: index))))
            index += 1
        }
        return out
    }
}

func fillIntervals(_ values: [Interval]) -> [RmAlgebrasInterval] {
    var out: [RmAlgebrasInterval] = []
    for value in values {
        var slot = RmAlgebrasInterval()
        slot.lo = value.lo
        slot.hi = value.hi
        out.append(slot)
    }
    if out.isEmpty {
        out.append(RmAlgebrasInterval())
    }
    return out
}

func takeIntervals(_ raw: [RmAlgebrasInterval], _ count: Int) -> [Interval] {
    var out: [Interval] = []
    var index = 0
    let limit = min(count, raw.count)
    while index < limit {
        out.append(Interval(lo: raw[index].lo, hi: raw[index].hi))
        index += 1
    }
    return out
}

