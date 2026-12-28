// DO NOT EDIT. tools/gen_swift.py writes this file.
// Generated from the C headers of ricemath-algebras.
import CRiceMathAlgebras

/// Parts of `toAxisAngleResult`.
public struct toAxisAngleResult: Sendable, Equatable {
    public var axis: [Double]
    public var angle: Double
    /// Store the parts.
    public init(axis: [Double], angle: Double) {
        self.axis = axis
        self.angle = angle
    }
}

/// Parts of `toEulerResult`.
public struct toEulerResult: Sendable, Equatable {
    public var angles: [Double]
    public var gimbal: Int32
    /// Store the parts.
    public init(angles: [Double], gimbal: Int32) {
        self.angles = angles
        self.gimbal = gimbal
    }
}

/// Parts of `expDerivationResult`.
public struct expDerivationResult: Sendable, Equatable {
    public var outM: [Double]
    public var outDefect: Double
    /// Store the parts.
    public init(outM: [Double], outDefect: Double) {
        self.outM = outM
        self.outDefect = outDefect
    }
}

/// Return the kind of a C return code.
public func errorKind(_ code: Int32) -> ErrorKind {
    ErrorKind.from(code: rm_algebras_error_kind(code))
}

/// Return the C name of the kind of a return code.
public func errorKindName(_ code: Int32) -> String {
    guard let text = rm_algebras_error_kind_name(code) else { return "unknown" }
    return String(cString: text)
}

/// Return the version text of the C library.
public func version() -> String {
    guard let text = rm_algebras_version() else { return "" }
    return String(cString: text)
}

/// The sign (-1 or 1, unitless) and the index (unitless) of the basis product `e_i e_j` of...
public func basisProduct(_ gammas: [Int8], _ i: Int, _ j: Int) throws -> BasisProduct {
    var hold0 = gammas
    if hold0.isEmpty { hold0 = [0] }
    let outSignP = UnsafeMutablePointer<Int8>.allocate(capacity: 1)
    outSignP.initialize(to: 0)
    defer { outSignP.deinitialize(count: 1); outSignP.deallocate() }
    let outIndexP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    outIndexP.initialize(to: 0)
    defer { outIndexP.deinitialize(count: 1); outIndexP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_basis_product(p0.baseAddress!, gammas.count, i, j, outSignP, outIndexP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return BasisProduct(sign: outSignP.pointee, index: Int(outIndexP.pointee))
}

/// The product `a b` (unitless) of two elements.
public func mul(_ sig: [Int8], _ a: [Double], _ b: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = b
    if hold2.isEmpty { hold2 = [0] }
    var out3 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_cd_mul(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, a.count, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out3.prefix(a.count))
}

/// The conjugate (unitless) of `a`.
public func conj(_ sig: [Int8], _ a: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_cd_conj(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count))
}

/// The inverse (unitless) of `a`.
public func inverse(_ sig: [Int8], _ a: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_division_inverse(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count))
}

/// The right quotient `a b^-1` (unitless).
public func divRight(_ sig: [Int8], _ a: [Double], _ b: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = b
    if hold2.isEmpty { hold2 = [0] }
    var out3 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_division_div_right(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, a.count, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out3.prefix(a.count))
}

/// The left quotient `b^-1 a` (unitless).
public func divLeft(_ sig: [Int8], _ a: [Double], _ b: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = b
    if hold2.isEmpty { hold2 = [0] }
    var out3 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_division_div_left(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, a.count, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out3.prefix(a.count))
}

/// The commutator `a b - b a` (unitless).
public func commutator(_ sig: [Int8], _ a: [Double], _ b: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = b
    if hold2.isEmpty { hold2 = [0] }
    var out3 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_division_commutator(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, a.count, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out3.prefix(a.count))
}

/// The associator `(a b) c - a (b c)` (unitless).
public func associator(_ sig: [Int8], _ a: [Double], _ b: [Double], _ c: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = b
    if hold2.isEmpty { hold2 = [0] }
    var hold3 = c
    if hold3.isEmpty { hold3 = [0] }
    var out4 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                hold3.withUnsafeBufferPointer { p3 in
                    out4.withUnsafeMutableBufferPointer { p4 in
                        rm_algebras_division_associator(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, c.count, p4.baseAddress!, a.count, detailP)
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out4.prefix(a.count))
}

/// The left Moufang defect (unitless).
public func moufangLeft(_ sig: [Int8], _ x: [Double], _ y: [Double], _ z: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = x
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = y
    if hold2.isEmpty { hold2 = [0] }
    var hold3 = z
    if hold3.isEmpty { hold3 = [0] }
    var out4 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                hold3.withUnsafeBufferPointer { p3 in
                    out4.withUnsafeMutableBufferPointer { p4 in
                        rm_algebras_division_moufang_left(p0.baseAddress!, sig.count, p1.baseAddress!, x.count, p2.baseAddress!, y.count, p3.baseAddress!, z.count, p4.baseAddress!, x.count, detailP)
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out4.prefix(x.count))
}

/// The right Moufang defect (unitless).
public func moufangRight(_ sig: [Int8], _ x: [Double], _ y: [Double], _ z: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = x
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = y
    if hold2.isEmpty { hold2 = [0] }
    var hold3 = z
    if hold3.isEmpty { hold3 = [0] }
    var out4 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                hold3.withUnsafeBufferPointer { p3 in
                    out4.withUnsafeMutableBufferPointer { p4 in
                        rm_algebras_division_moufang_right(p0.baseAddress!, sig.count, p1.baseAddress!, x.count, p2.baseAddress!, y.count, p3.baseAddress!, z.count, p4.baseAddress!, x.count, detailP)
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out4.prefix(x.count))
}

/// The middle Moufang defect (unitless).
public func moufangMiddle(_ sig: [Int8], _ x: [Double], _ y: [Double], _ z: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = x
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = y
    if hold2.isEmpty { hold2 = [0] }
    var hold3 = z
    if hold3.isEmpty { hold3 = [0] }
    var out4 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                hold3.withUnsafeBufferPointer { p3 in
                    out4.withUnsafeMutableBufferPointer { p4 in
                        rm_algebras_division_moufang_middle(p0.baseAddress!, sig.count, p1.baseAddress!, x.count, p2.baseAddress!, y.count, p3.baseAddress!, z.count, p4.baseAddress!, x.count, detailP)
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out4.prefix(x.count))
}

/// The norm (unitless) of `a`.
public func norm(_ sig: [Int8], _ a: [Double]) throws -> Double {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    let outP = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            rm_algebras_cd_norm(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, outP, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Dual `sin`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualSin(_ x: [Double]) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_sin(p0.baseAddress!, x.count, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Dual `cos`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualCos(_ x: [Double]) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_cos(p0.baseAddress!, x.count, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Dual `tan`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualTan(_ x: [Double]) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_tan(p0.baseAddress!, x.count, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Dual `sinh`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualSinh(_ x: [Double]) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_sinh(p0.baseAddress!, x.count, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Dual `cosh`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualCosh(_ x: [Double]) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_cosh(p0.baseAddress!, x.count, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Dual `tanh`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualTanh(_ x: [Double]) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_tanh(p0.baseAddress!, x.count, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Dual `atan`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualAtan(_ x: [Double]) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_atan(p0.baseAddress!, x.count, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Dual `sqrt`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualSqrt(_ x: [Double]) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_sqrt(p0.baseAddress!, x.count, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Dual `powf`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualPowf(_ x: [Double], _ p: Double) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_powf(p0.baseAddress!, x.count, p, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Dual `asin`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualAsin(_ x: [Double]) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_asin(p0.baseAddress!, x.count, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Dual `acos`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualAcos(_ x: [Double]) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_acos(p0.baseAddress!, x.count, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Dual `asinh`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualAsinh(_ x: [Double]) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_asinh(p0.baseAddress!, x.count, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Dual `acosh`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualAcosh(_ x: [Double]) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_acosh(p0.baseAddress!, x.count, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Dual `atanh`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualAtanh(_ x: [Double]) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_atanh(p0.baseAddress!, x.count, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Dual `exp_m1`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualExpM1(_ x: [Double]) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_exp_m1(p0.baseAddress!, x.count, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Dual `ln_1p`: two coefficients of the value and its seeded derivative; lengths must be 2.
public func dualLn1p(_ x: [Double]) throws -> [Double] {
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(x.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_dual_ln_1p(p0.baseAddress!, x.count, p1.baseAddress!, x.count, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out1.prefix(x.count))
}

/// Element exponential (dimensionless); trailing output slots stay intact.
public func exp(_ sig: [Int8], _ a: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_exp(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count))
}

/// Principal element logarithm (dimensionless); trailing output slots stay intact.
public func ln(_ sig: [Int8], _ a: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_ln(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count))
}

/// Real element power (dimensionless); trailing output slots stay intact.
public func powf(_ sig: [Int8], _ a: [Double], _ p: Double) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_powf(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count))
}

/// Element sine (radians); trailing output slots stay intact.
public func sin(_ sig: [Int8], _ a: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_sin(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count))
}

/// Element cosine (radians); trailing output slots stay intact.
public func cos(_ sig: [Int8], _ a: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_cos(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count))
}

/// Element hyperbolic sine (dimensionless); trailing output slots stay intact.
public func sinh(_ sig: [Int8], _ a: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_sinh(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count))
}

/// Element hyperbolic cosine (dimensionless); trailing output slots stay intact.
public func cosh(_ sig: [Int8], _ a: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_cosh(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count))
}

/// Row-major left multiplication matrix, retaining the units of a.
public func leftMulMatrix(_ sig: [Int8], _ a: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count * a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_left_mul_matrix(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count * a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count * a.count))
}

/// Row-major right multiplication matrix, retaining the units of a.
public func rightMulMatrix(_ sig: [Int8], _ a: [Double]) throws -> [Double] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count * a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_right_mul_matrix(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count * a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count * a.count))
}

/// Seven-dimensional cross product: u, v and out each hold exactly seven doubles; output u...
public func cross7(_ u: [Double], _ v: [Double]) throws -> [Double] {
    if u.count != 7 {
        throw AlgebraError.invalid("u", 0,
            "the length must be 7", expected: 7, found: UInt64(u.count))
    }
    if v.count != 7 {
        throw AlgebraError.invalid("v", 1,
            "the length must be 7", expected: 7, found: UInt64(v.count))
    }
    var hold0 = u
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = v
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(7, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_cross7(p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out2
}

/// Two-term zero-divisor pairs `[i,j,s,k,l,t]` (dimensionless); writes the available prefi...
public func twoTermZeroDivisors(_ sig: [Int8]) throws -> [[Int8]] {
    let hold = sig.isEmpty ? [Int8(0)] : sig
    let countP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    countP.initialize(to: 0)
    defer { countP.deinitialize(count: 1); countP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    var probeRows = [(Int8, Int8, Int8, Int8, Int8, Int8)](repeating:
        (0, 0, 0, 0, 0, 0), count: 1)
    let probe = hold.withUnsafeBufferPointer { sigP in
        probeRows.withUnsafeMutableBufferPointer { outP in
            rm_algebras_two_term_zero_divisors(
                sigP.baseAddress!, sig.count, outP.baseAddress!, 0,
                countP, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(probe, detailP.pointee)
    let total = countP.pointee
    if total == 0 { return [] }
    var rows = [(Int8, Int8, Int8, Int8, Int8, Int8)](repeating:
        (0, 0, 0, 0, 0, 0), count: total)
    let code = hold.withUnsafeBufferPointer { sigP in
        rows.withUnsafeMutableBufferPointer { outP in
            rm_algebras_two_term_zero_divisors(
                sigP.baseAddress!, sig.count, outP.baseAddress!, total,
                countP, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return rows.map { [$0.0, $0.1, $0.2, $0.3, $0.4, $0.5] }
}

/// Tests a nonzero ordered zero-divisor pair exactly; out receives `int32_t` 0 or 1 (dimen...
public func isZeroDivisorPair(_ sig: [Int8], _ a: [Double], _ b: [Double]) throws -> Bool {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = b
    if hold2.isEmpty { hold2 = [0] }
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                rm_algebras_is_zero_divisor_pair(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, outP, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee != 0
}

/// Tests commutativity of the signature; out receives `int32_t` 0 or 1 (dimensionless).
public func isCommutative(_ sig: [Int8]) throws -> Bool {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_is_commutative(p0.baseAddress!, sig.count, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee != 0
}

/// Tests associativity of the signature; out receives `int32_t` 0 or 1 (dimensionless).
public func isAssociative(_ sig: [Int8]) throws -> Bool {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_is_associative(p0.baseAddress!, sig.count, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee != 0
}

/// Tests alternativity of the signature; out receives `int32_t` 0 or 1 (dimensionless).
public func isAlternative(_ sig: [Int8]) throws -> Bool {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_is_alternative(p0.baseAddress!, sig.count, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee != 0
}

/// Tests flexibility of the signature; out receives `int32_t` 0 or 1 (dimensionless).
public func isFlexible(_ sig: [Int8]) throws -> Bool {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_is_flexible(p0.baseAddress!, sig.count, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee != 0
}

/// Tests the composition property of the signature; out receives `int32_t` 0 or 1 (dimensi...
public func isComposition(_ sig: [Int8]) throws -> Bool {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_is_composition(p0.baseAddress!, sig.count, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee != 0
}

/// Hyperbolic polar form `[rho, phi]` (unitless) of `z`; `z` and out hold exactly two doub...
public func splitPolar(_ z: [Double]) throws -> [Double] {
    if z.count != 2 {
        throw AlgebraError.invalid("z", 0,
            "the length must be 2", expected: 2, found: UInt64(z.count))
    }
    var hold0 = z
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(2, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_split_polar(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Null-basis coordinates (unitless) of `z`; `z` and out hold exactly two doubles.
public func toNullBasis(_ z: [Double]) throws -> [Double] {
    if z.count != 2 {
        throw AlgebraError.invalid("z", 0,
            "the length must be 2", expected: 2, found: UInt64(z.count))
    }
    var hold0 = z
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(2, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_to_null_basis(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Split-complex number (unitless) of null-basis coordinates `p`; `p` and out hold exactly...
public func fromNullBasis(_ p: [Double]) throws -> [Double] {
    if p.count != 2 {
        throw AlgebraError.invalid("p", 0,
            "the length must be 2", expected: 2, found: UInt64(p.count))
    }
    var hold0 = p
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(2, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_from_null_basis(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Split-complex square root (unitless) of `z`; `z` and out hold exactly two doubles.
public func splitSqrt(_ z: [Double]) throws -> [Double] {
    if z.count != 2 {
        throw AlgebraError.invalid("z", 0,
            "the length must be 2", expected: 2, found: UInt64(z.count))
    }
    var hold0 = z
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(2, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_split_sqrt(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Split-complex sine (radians) of `z`; `z` and out hold exactly two doubles.
public func splitSin(_ z: [Double]) throws -> [Double] {
    if z.count != 2 {
        throw AlgebraError.invalid("z", 0,
            "the length must be 2", expected: 2, found: UInt64(z.count))
    }
    var hold0 = z
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(2, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_split_sin(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Split-complex cosine (radians) of `z`; `z` and out hold exactly two doubles.
public func splitCos(_ z: [Double]) throws -> [Double] {
    if z.count != 2 {
        throw AlgebraError.invalid("z", 0,
            "the length must be 2", expected: 2, found: UInt64(z.count))
    }
    var hold0 = z
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(2, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_split_cos(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Matrix entries (row-major, unitless) of split quaternion `q`; `q` and out hold exactly...
public func splitQuaternionToMatrix(_ q: [Double]) throws -> [Double] {
    if q.count != 4 {
        throw AlgebraError.invalid("q", 0,
            "the length must be 4", expected: 4, found: UInt64(q.count))
    }
    var hold0 = q
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(4, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_split_quaternion_to_matrix(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Split quaternion (unitless) of matrix entries `m` (row-major); `m` and out hold exactly...
public func splitQuaternionFromMatrix(_ m: [Double]) throws -> [Double] {
    if m.count != 4 {
        throw AlgebraError.invalid("m", 0,
            "the length must be 4", expected: 4, found: UInt64(m.count))
    }
    var hold0 = m
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(4, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_split_quaternion_from_matrix(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Split-complex number (unitless) from polar `rho` and `phi`; out holds exactly two doubles.
public func splitFromPolar(_ rho: Double, _ phi: Double) throws -> [Double] {
    var out0 = [Double](repeating: 0, count: max(2, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = out0.withUnsafeMutableBufferPointer { p0 in
        rm_algebras_split_from_polar(rho, phi, p0.baseAddress!, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out0
}

/// The kind (`int8_t`, unitless) of split quaternion `q`; `q` holds exactly four doubles.
public func splitQuaternionKind(_ q: [Double]) throws -> Int8 {
    if q.count != 4 {
        throw AlgebraError.invalid("q", 0,
            "the length must be 4", expected: 4, found: UInt64(q.count))
    }
    var hold0 = q
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Int8>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_split_quaternion_kind(p0.baseAddress!, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Normalizes x to lowest terms; den 0 or an overflow is an error.
public func ratioNew(_ x: [Ratio]) throws -> [Ratio] {
    if x.count != 1 {
        throw AlgebraError.invalid("x", 0,
            "the length must be 1", expected: 1, found: UInt64(x.count))
    }
    var hold0 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(x.count, 1))
    fillRatios(x, &hold0)
    var out1 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(1, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_ratio_new(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeRatios(out1, 1)
}

/// Exact inverse 1/x (unit: inverse of the unit of x); zero is NO_VALUE.
public func ratioInverse(_ x: [Ratio]) throws -> [Ratio] {
    if x.count != 1 {
        throw AlgebraError.invalid("x", 0,
            "the length must be 1", expected: 1, found: UInt64(x.count))
    }
    var hold0 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(x.count, 1))
    fillRatios(x, &hold0)
    var out1 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(1, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_ratio_inverse(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeRatios(out1, 1)
}

/// Exact product of a and b in the algebra of sig; out holds 2^sig_len fractions (unit: pr...
public func exactMul(_ sig: [Int8], _ a: [Ratio], _ b: [Ratio]) throws -> [Ratio] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(a.count, 1))
    fillRatios(a, &hold1)
    var hold2 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(b.count, 1))
    fillRatios(b, &hold2)
    var out3 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_exact_mul(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, a.count, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeRatios(out3, a.count)
}

/// Exact conjugate of a; out holds 2^sig_len fractions (same unit as a).
public func exactConj(_ sig: [Int8], _ a: [Ratio]) throws -> [Ratio] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(a.count, 1))
    fillRatios(a, &hold1)
    var out2 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_exact_conj(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeRatios(out2, a.count)
}

/// Exact norm of a (unit: square of the unit of a).
public func exactNorm(_ sig: [Int8], _ a: [Ratio]) throws -> [Ratio] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(a.count, 1))
    fillRatios(a, &hold1)
    var out2 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(1, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_exact_norm(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeRatios(out2, 1)
}

/// Big fraction in decimal text "p/q" or "p" -> lowest terms "p/q". The size with the 0 by...
public func bigRatioNormalize(_ x: String) throws -> String {
    let neededP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    neededP.initialize(to: 0)
    defer { neededP.deinitialize(count: 1); neededP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    var dummy = [CChar](repeating: 0, count: 1)
    let probe = x.withCString { xP in
        dummy.withUnsafeMutableBufferPointer { outP in
            rm_algebras_big_ratio_normalize(xP, outP.baseAddress!, 0, neededP, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(probe, detailP.pointee)
    let cap = neededP.pointee
    if cap <= 1 { return "" }
    var buf = [CChar](repeating: 0, count: cap)
    let code = x.withCString { xP in
        buf.withUnsafeMutableBufferPointer { outP in
            rm_algebras_big_ratio_normalize(xP, outP.baseAddress!, cap, neededP, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    let bytes = buf.prefix { $0 != 0 }.map { UInt8(bitPattern: $0) }
    return String(decoding: bytes, as: UTF8.self)
}

/// Exact quotient x/y of two big fractions in decimal text; same buffer rule; y = 0 is NO_...
public func bigRatioQuotient(_ x: String, _ y: String) throws -> String {
    let neededP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    neededP.initialize(to: 0)
    defer { neededP.deinitialize(count: 1); neededP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    var dummy = [CChar](repeating: 0, count: 1)
    let probe = x.withCString { xP in
        y.withCString { yP in
            dummy.withUnsafeMutableBufferPointer { outP in
                rm_algebras_big_ratio_quotient(
                    xP, yP, outP.baseAddress!, 0, neededP, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(probe, detailP.pointee)
    let cap = neededP.pointee
    if cap <= 1 { return "" }
    var buf = [CChar](repeating: 0, count: cap)
    let code = x.withCString { xP in
        y.withCString { yP in
            buf.withUnsafeMutableBufferPointer { outP in
                rm_algebras_big_ratio_quotient(
                    xP, yP, outP.baseAddress!, cap, neededP, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    let bytes = buf.prefix { $0 != 0 }.map { UInt8(bitPattern: $0) }
    return String(decoding: bytes, as: UTF8.self)
}

/// Interval product: contains the product of every pair of elements of a and b (unit: prod...
public func intervalMul(_ sig: [Int8], _ a: [Interval], _ b: [Interval]) throws -> [Interval] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    let hold1 = fillIntervals(a)
    let hold2 = fillIntervals(b)
    var out3 = [RmAlgebrasInterval](
        repeating: RmAlgebrasInterval(), count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_interval_mul(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, a.count, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeIntervals(out3, a.count)
}

/// Interval inverse; NO_VALUE when the norm interval holds 0 (unit: inverse of the unit of...
public func intervalInverse(_ sig: [Int8], _ a: [Interval]) throws -> [Interval] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    let hold1 = fillIntervals(a)
    var out2 = [RmAlgebrasInterval](
        repeating: RmAlgebrasInterval(), count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_interval_inverse(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeIntervals(out2, a.count)
}

/// Interval norm (unit: square of the unit of a).
public func intervalNorm(_ sig: [Int8], _ a: [Interval]) throws -> [Interval] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    let hold1 = fillIntervals(a)
    var out2 = [RmAlgebrasInterval](
        repeating: RmAlgebrasInterval(), count: max(1, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_interval_norm(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeIntervals(out2, 1)
}

/// Number of steps (2n - 1) of a bracketing of n factors; n = 0 is INVALID_INPUT. This is...
public func bracketingLength(_ n: Int) throws -> Int {
    let outP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = rm_algebras_bracketing_length(n, outP, detailP)
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Int(outP.pointee)
}

/// Checks the steps; *stack is the stack size in elements. A bad step is INVALID_INPUT (fi...
public func checkExpression(_ steps: [Int32], _ inputCount: Int) throws -> Int {
    var hold0 = steps
    if hold0.isEmpty { hold0 = [0] }
    let stackP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    stackP.initialize(to: 0)
    defer { stackP.deinitialize(count: 1); stackP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_check_expression(p0.baseAddress!, steps.count, inputCount, stackP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Int(stackP.pointee)
}

/// Step codes of ((x0 x1) x2) ... ; *written is the step count (2n - 1); a short out is IN...
public func leftBracketing(_ n: Int) throws -> [Int32] {
    let length = try bracketingLength(n)
    var out = [Int32](repeating: 0, count: max(length, 1))
    let writtenP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    writtenP.initialize(to: 0)
    defer { writtenP.deinitialize(count: 1); writtenP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code = out.withUnsafeMutableBufferPointer { outP in
        rm_algebras_left_bracketing(n, outP.baseAddress!, length, writtenP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out.prefix(writtenP.pointee))
}

/// Step codes of x0 (x1 (x2 ...)); same buffer rule.
public func rightBracketing(_ n: Int) throws -> [Int32] {
    let length = try bracketingLength(n)
    var out = [Int32](repeating: 0, count: max(length, 1))
    let writtenP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    writtenP.initialize(to: 0)
    defer { writtenP.deinitialize(count: 1); writtenP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code = out.withUnsafeMutableBufferPointer { outP in
        rm_algebras_right_bracketing(n, outP.baseAddress!, length, writtenP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out.prefix(writtenP.pointee))
}

/// Step codes of the balanced bracketing; same buffer rule.
public func balancedBracketing(_ n: Int) throws -> [Int32] {
    let length = try bracketingLength(n)
    var out = [Int32](repeating: 0, count: max(length, 1))
    let writtenP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    writtenP.initialize(to: 0)
    defer { writtenP.deinitialize(count: 1); writtenP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code = out.withUnsafeMutableBufferPointer { outP in
        rm_algebras_balanced_bracketing(n, outP.baseAddress!, length, writtenP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out.prefix(writtenP.pointee))
}

/// Number of bracketings of n factors (Catalan number); n = 0 or an overflow of uint64_t i...
public func bracketingCount(_ n: Int) throws -> UInt64 {
    let outP = UnsafeMutablePointer<UInt64>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = rm_algebras_bracketing_count(n, outP, detailP)
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Replaces word by the next bracketing; *more is 1, or 0 when word was the last one (word...
public func nextBracketing(_ word: [Int32]) throws -> NextBracketing {
    var copy = word.isEmpty ? [Int32(0)] : word
    let moreP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    moreP.initialize(to: 0)
    defer { moreP.deinitialize(count: 1); moreP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code = copy.withUnsafeMutableBufferPointer { wordP in
        rm_algebras_next_bracketing(
            wordP.baseAddress!, word.count, moreP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    let kept = word.isEmpty ? [] : copy
    return NextBracketing(word: kept, more: moreP.pointee != 0)
}

/// Interval conjugate; out holds 2^sig_len intervals.
public func conjInterval(_ sig: [Int8], _ a: [Interval]) throws -> [Interval] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    let hold1 = fillIntervals(a)
    var out2 = [RmAlgebrasInterval](
        repeating: RmAlgebrasInterval(), count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_conj_interval(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeIntervals(out2, a.count)
}

/// Interval associator (a b) c - a (b c); out holds 2^sig_len intervals.
public func associatorInterval(_ sig: [Int8], _ a: [Interval], _ b: [Interval], _ c: [Interval]) throws -> [Interval] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    let hold1 = fillIntervals(a)
    let hold2 = fillIntervals(b)
    let hold3 = fillIntervals(c)
    var out4 = [RmAlgebrasInterval](
        repeating: RmAlgebrasInterval(), count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                hold3.withUnsafeBufferPointer { p3 in
                    out4.withUnsafeMutableBufferPointer { p4 in
                        rm_algebras_associator_interval(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, c.count, p4.baseAddress!, a.count, detailP)
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeIntervals(out4, a.count)
}

/// Evaluates a postfix expression; inputs holds input_count * 2^sig_len intervals; out hol...
public func evaluateInterval(_ sig: [Int8], _ steps: [Int32], _ inputs: [Interval], _ inputCount: Int) throws -> [Interval] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = steps
    if hold1.isEmpty { hold1 = [0] }
    let hold2 = fillIntervals(inputs)
    var out3 = [RmAlgebrasInterval](
        repeating: RmAlgebrasInterval(), count: max(1 << sig.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_evaluate_interval(p0.baseAddress!, sig.count, p1.baseAddress!, steps.count, p2.baseAddress!, inputs.count, inputCount, p3.baseAddress!, 1 << sig.count, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeIntervals(out3, 1 << sig.count)
}

/// Bound over every bracketing of the product of factor_count factors; factors holds facto...
public func productAllOrdersInterval(_ sig: [Int8], _ factors: [Interval], _ factorCount: Int) throws -> [Interval] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    let hold1 = fillIntervals(factors)
    var out2 = [RmAlgebrasInterval](
        repeating: RmAlgebrasInterval(), count: max(1 << sig.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_product_all_orders_interval(p0.baseAddress!, sig.count, p1.baseAddress!, factors.count, factorCount, p2.baseAddress!, 1 << sig.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeIntervals(out2, 1 << sig.count)
}

/// Fast quaternion product; a, b and out hold four doubles each.
public func quaternionMul(_ a: [Double], _ b: [Double]) throws -> [Double] {
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = b
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_quaternion_mul(p0.baseAddress!, a.count, p1.baseAddress!, b.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count))
}

/// Fast octonion product; a, b and out hold eight doubles each.
public func octonionMul(_ a: [Double], _ b: [Double]) throws -> [Double] {
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = b
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_octonion_mul(p0.baseAddress!, a.count, p1.baseAddress!, b.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count))
}

/// Fast split-octonion product; a, b and out hold eight doubles each.
public func splitOctonionMul(_ a: [Double], _ b: [Double]) throws -> [Double] {
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = b
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_split_octonion_mul(p0.baseAddress!, a.count, p1.baseAddress!, b.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count))
}

/// Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the an...
public func rotate(_ q: [Double], _ v: [Double]) throws -> [Double] {
    if q.count != 4 {
        throw AlgebraError.invalid("q", 0,
            "the length must be 4", expected: 4, found: UInt64(q.count))
    }
    if v.count != 3 {
        throw AlgebraError.invalid("v", 1,
            "the length must be 3", expected: 3, found: UInt64(v.count))
    }
    var hold0 = q
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = v
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(3, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_rotate(p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out2
}

/// Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the an...
public func rotationToMatrix(_ q: [Double]) throws -> [Double] {
    if q.count != 4 {
        throw AlgebraError.invalid("q", 0,
            "the length must be 4", expected: 4, found: UInt64(q.count))
    }
    var hold0 = q
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(9, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_rotation_to_matrix(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the an...
public func fromAxisAngle(_ axis: [Double], _ angle: Double) throws -> [Double] {
    if axis.count != 3 {
        throw AlgebraError.invalid("axis", 0,
            "the length must be 3", expected: 3, found: UInt64(axis.count))
    }
    var hold0 = axis
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(4, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_from_axis_angle(p0.baseAddress!, angle, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the an...
public func angleBetween(_ a: [Double], _ b: [Double]) throws -> Double {
    if a.count != 3 {
        throw AlgebraError.invalid("a", 0,
            "the length must be 3", expected: 3, found: UInt64(a.count))
    }
    if b.count != 3 {
        throw AlgebraError.invalid("b", 1,
            "the length must be 3", expected: 3, found: UInt64(b.count))
    }
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = b
    if hold1.isEmpty { hold1 = [0] }
    let outP = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            rm_algebras_angle_between(p0.baseAddress!, p1.baseAddress!, outP, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the an...
public func slerp(_ a: [Double], _ b: [Double], _ t: Double) throws -> [Double] {
    if a.count != 4 {
        throw AlgebraError.invalid("a", 0,
            "the length must be 4", expected: 4, found: UInt64(a.count))
    }
    if b.count != 4 {
        throw AlgebraError.invalid("b", 1,
            "the length must be 4", expected: 4, found: UInt64(b.count))
    }
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = b
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(4, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_slerp(p0.baseAddress!, p1.baseAddress!, t, p2.baseAddress!, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out2
}

/// Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the an...
public func rotateU(_ q: [Double], _ cq: [Double], _ v: [Double], _ cv: [Double]) throws -> UncertainResult {
    if q.count != 4 {
        throw AlgebraError.invalid("q", 0,
            "the length must be 4", expected: 4, found: UInt64(q.count))
    }
    if cq.count != 9 {
        throw AlgebraError.invalid("cq", 1,
            "the length must be 9", expected: 9, found: UInt64(cq.count))
    }
    if v.count != 3 {
        throw AlgebraError.invalid("v", 2,
            "the length must be 3", expected: 3, found: UInt64(v.count))
    }
    if cv.count != 9 {
        throw AlgebraError.invalid("cv", 3,
            "the length must be 9", expected: 9, found: UInt64(cv.count))
    }
    var hold0 = q
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = cq
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = v
    if hold2.isEmpty { hold2 = [0] }
    var hold3 = cv
    if hold3.isEmpty { hold3 = [0] }
    var out4 = [Double](repeating: 0, count: max(3, 1))
    var out5 = [Double](repeating: 0, count: max(9, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                hold3.withUnsafeBufferPointer { p3 in
                    out4.withUnsafeMutableBufferPointer { p4 in
                        out5.withUnsafeMutableBufferPointer { p5 in
                            rm_algebras_rotate_u(p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, p3.baseAddress!, p4.baseAddress!, p5.baseAddress!, detailP)
                        }
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return UncertainResult(value: out4, covariance: out5)
}

/// Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the an...
public func composeU(_ a: [Double], _ ca: [Double], _ b: [Double], _ cb: [Double]) throws -> UncertainResult {
    if a.count != 4 {
        throw AlgebraError.invalid("a", 0,
            "the length must be 4", expected: 4, found: UInt64(a.count))
    }
    if ca.count != 9 {
        throw AlgebraError.invalid("ca", 1,
            "the length must be 9", expected: 9, found: UInt64(ca.count))
    }
    if b.count != 4 {
        throw AlgebraError.invalid("b", 2,
            "the length must be 4", expected: 4, found: UInt64(b.count))
    }
    if cb.count != 9 {
        throw AlgebraError.invalid("cb", 3,
            "the length must be 9", expected: 9, found: UInt64(cb.count))
    }
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = ca
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = b
    if hold2.isEmpty { hold2 = [0] }
    var hold3 = cb
    if hold3.isEmpty { hold3 = [0] }
    var out4 = [Double](repeating: 0, count: max(4, 1))
    var out5 = [Double](repeating: 0, count: max(9, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                hold3.withUnsafeBufferPointer { p3 in
                    out4.withUnsafeMutableBufferPointer { p4 in
                        out5.withUnsafeMutableBufferPointer { p5 in
                            rm_algebras_compose_u(p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, p3.baseAddress!, p4.baseAddress!, p5.baseAddress!, detailP)
                        }
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return UncertainResult(value: out4, covariance: out5)
}

/// Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the an...
public func inverseRotationU(_ q: [Double], _ cq: [Double]) throws -> UncertainResult {
    if q.count != 4 {
        throw AlgebraError.invalid("q", 0,
            "the length must be 4", expected: 4, found: UInt64(q.count))
    }
    if cq.count != 9 {
        throw AlgebraError.invalid("cq", 1,
            "the length must be 9", expected: 9, found: UInt64(cq.count))
    }
    var hold0 = q
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = cq
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(4, 1))
    var out3 = [Double](repeating: 0, count: max(9, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_inverse_rotation_u(p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, p3.baseAddress!, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return UncertainResult(value: out2, covariance: out3)
}

/// Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the an...
public func rotationFromMatrix(_ matrix: [Double]) throws -> [Double] {
    if matrix.count != 9 {
        throw AlgebraError.invalid("matrix", 0,
            "the length must be 9", expected: 9, found: UInt64(matrix.count))
    }
    var hold0 = matrix
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(4, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_rotation_from_matrix(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the an...
public func toAxisAngle(_ q: [Double]) throws -> toAxisAngleResult {
    if q.count != 4 {
        throw AlgebraError.invalid("q", 0,
            "the length must be 4", expected: 4, found: UInt64(q.count))
    }
    var hold0 = q
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(3, 1))
    let angleP = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    angleP.initialize(to: 0)
    defer { angleP.deinitialize(count: 1); angleP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_to_axis_angle(p0.baseAddress!, p1.baseAddress!, angleP, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return toAxisAngleResult(axis: out1, angle: angleP.pointee)
}

/// Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the an...
public func fromRotationVector(_ vector: [Double]) throws -> [Double] {
    if vector.count != 3 {
        throw AlgebraError.invalid("vector", 0,
            "the length must be 3", expected: 3, found: UInt64(vector.count))
    }
    var hold0 = vector
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(4, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_from_rotation_vector(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the an...
public func toRotationVector(_ q: [Double]) throws -> [Double] {
    if q.count != 4 {
        throw AlgebraError.invalid("q", 0,
            "the length must be 4", expected: 4, found: UInt64(q.count))
    }
    var hold0 = q
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(3, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_to_rotation_vector(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the an...
public func fromEuler(_ angles: [Double], _ order: Int32) throws -> [Double] {
    if angles.count != 3 {
        throw AlgebraError.invalid("angles", 0,
            "the length must be 3", expected: 3, found: UInt64(angles.count))
    }
    var hold0 = angles
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(4, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_from_euler(p0.baseAddress!, order, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the an...
public func toEuler(_ q: [Double], _ order: Int32) throws -> toEulerResult {
    if q.count != 4 {
        throw AlgebraError.invalid("q", 0,
            "the length must be 4", expected: 4, found: UInt64(q.count))
    }
    var hold0 = q
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(3, 1))
    let gimbalP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    gimbalP.initialize(to: 0)
    defer { gimbalP.deinitialize(count: 1); gimbalP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_to_euler(p0.baseAddress!, order, p1.baseAddress!, gimbalP, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return toEulerResult(angles: out1, gimbal: gimbalP.pointee)
}

/// Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the an...
public func meanRotation(_ quaternions: [Double], _ weights: [Double]) throws -> [Double] {
    let count = weights.count
    if quaternions.count != count * 4 {
        throw AlgebraError.invalid("quaternions", 0, "the length must be 4 times the weights")
    }
    let holdQ = quaternions.isEmpty ? [0.0] : quaternions
    let holdW = weights.isEmpty ? [0.0] : weights
    var out = [Double](repeating: 0, count: 4)
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code = holdQ.withUnsafeBufferPointer { qP in
        holdW.withUnsafeBufferPointer { wP in
            out.withUnsafeMutableBufferPointer { outP in
                rm_algebras_mean_rotation(
                    qP.baseAddress!, wP.baseAddress!, count,
                    outP.baseAddress!, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out
}

/// Product with covariance; cov_a, cov_b, cov_out hold dim*dim doubles.
public func mulU(
    _ sig: [Int8], _ a: [Double], _ covA: [Double],
    _ b: [Double], _ covB: [Double]
) throws -> UncertainResult {
    let dim = 1 << sig.count
    let square = dim * dim
    if a.count != dim { throw AlgebraError.invalid("a", 1, "the length must match") }
    if b.count != dim { throw AlgebraError.invalid("b", 3, "the length must match") }
    if covA.count != square {
        throw AlgebraError.invalid("covA", 2, "the length must match")
    }
    if covB.count != square {
        throw AlgebraError.invalid("covB", 4, "the length must match")
    }
    let holdSig = sig.isEmpty ? [Int8(0)] : sig
    var out = [Double](repeating: 0, count: max(dim, 1))
    var cov = [Double](repeating: 0, count: max(square, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code = holdSig.withUnsafeBufferPointer { sigP in
        a.withUnsafeBufferPointer { aP in
            covA.withUnsafeBufferPointer { caP in
                b.withUnsafeBufferPointer { bP in
                    covB.withUnsafeBufferPointer { cbP in
                        out.withUnsafeMutableBufferPointer { outP in
                            cov.withUnsafeMutableBufferPointer { covP in
                                rm_algebras_mul_u(
                                    sigP.baseAddress!, sig.count,
                                    aP.baseAddress!, caP.baseAddress!,
                                    bP.baseAddress!, cbP.baseAddress!,
                                    outP.baseAddress!, covP.baseAddress!, detailP)
                            }
                        }
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return UncertainResult(
        value: Array(out.prefix(dim)), covariance: Array(cov.prefix(square)))
}

/// Exact associator (a b) c - a (b c); out holds 2^sig_len fractions (unit: product of the...
public func associatorExact(_ sig: [Int8], _ a: [Ratio], _ b: [Ratio], _ c: [Ratio]) throws -> [Ratio] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(a.count, 1))
    fillRatios(a, &hold1)
    var hold2 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(b.count, 1))
    fillRatios(b, &hold2)
    var hold3 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(c.count, 1))
    fillRatios(c, &hold3)
    var out4 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                hold3.withUnsafeBufferPointer { p3 in
                    out4.withUnsafeMutableBufferPointer { p4 in
                        rm_algebras_associator_exact(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, c.count, p4.baseAddress!, a.count, detailP)
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeRatios(out4, a.count)
}

/// Exact inverse of a; out holds 2^sig_len fractions; a zero norm is NO_VALUE (unit: inver...
public func inverseExact(_ sig: [Int8], _ a: [Ratio]) throws -> [Ratio] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(a.count, 1))
    fillRatios(a, &hold1)
    var out2 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_inverse_exact(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeRatios(out2, a.count)
}

/// Exact right quotient a inverse(b); out holds 2^sig_len fractions; a zero norm of b is N...
public func divRightExact(_ sig: [Int8], _ a: [Ratio], _ b: [Ratio]) throws -> [Ratio] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(a.count, 1))
    fillRatios(a, &hold1)
    var hold2 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(b.count, 1))
    fillRatios(b, &hold2)
    var out3 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_div_right_exact(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, a.count, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeRatios(out3, a.count)
}

/// Exact left quotient inverse(b) a; same buffer rule (unit: unit of a over unit of b).
public func divLeftExact(_ sig: [Int8], _ a: [Ratio], _ b: [Ratio]) throws -> [Ratio] {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(a.count, 1))
    fillRatios(a, &hold1)
    var hold2 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(b.count, 1))
    fillRatios(b, &hold2)
    var out3 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_div_left_exact(p0.baseAddress!, sig.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, a.count, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeRatios(out3, a.count)
}

/// Quartic of a sedenion v (v_len = 16 fractions); written to *out (unit: fourth power of...
public func zeroDivisorQuartic(_ v: [Ratio]) throws -> [Ratio] {
    var hold0 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(v.count, 1))
    fillRatios(v, &hold0)
    var out1 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(1, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_zero_divisor_quartic(p0.baseAddress!, v.count, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeRatios(out1, 1)
}

/// Determinant of the left multiplication matrix of a sedenion v (v_len = 16 fractions); *...
public func leftDeterminant(_ v: [Ratio]) throws -> [Ratio] {
    var hold0 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(v.count, 1))
    fillRatios(v, &hold0)
    var out1 = [RmAlgebrasRatio](
        repeating: RmAlgebrasRatio(), count: max(1, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_left_determinant(p0.baseAddress!, v.count, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return takeRatios(out1, 1)
}

/// Right quotient a inverse(b) with covariance; a, b, out hold 2^sig_len doubles; cov_a, c...
public func divRightU(
    _ sig: [Int8], _ a: [Double], _ covA: [Double],
    _ b: [Double], _ covB: [Double]
) throws -> UncertainResult {
    let dim = 1 << sig.count
    let square = dim * dim
    if a.count != dim { throw AlgebraError.invalid("a", 1, "the length must match") }
    if b.count != dim { throw AlgebraError.invalid("b", 3, "the length must match") }
    if covA.count != square {
        throw AlgebraError.invalid("covA", 2, "the length must match")
    }
    if covB.count != square {
        throw AlgebraError.invalid("covB", 4, "the length must match")
    }
    let holdSig = sig.isEmpty ? [Int8(0)] : sig
    var out = [Double](repeating: 0, count: max(dim, 1))
    var cov = [Double](repeating: 0, count: max(square, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code = holdSig.withUnsafeBufferPointer { sigP in
        a.withUnsafeBufferPointer { aP in
            covA.withUnsafeBufferPointer { caP in
                b.withUnsafeBufferPointer { bP in
                    covB.withUnsafeBufferPointer { cbP in
                        out.withUnsafeMutableBufferPointer { outP in
                            cov.withUnsafeMutableBufferPointer { covP in
                                rm_algebras_div_right_u(
                                    sigP.baseAddress!, sig.count,
                                    aP.baseAddress!, caP.baseAddress!,
                                    bP.baseAddress!, cbP.baseAddress!,
                                    outP.baseAddress!, covP.baseAddress!, detailP)
                            }
                        }
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return UncertainResult(
        value: Array(out.prefix(dim)), covariance: Array(cov.prefix(square)))
}

/// Left quotient inverse(b) a with covariance; same buffer rule.
public func divLeftU(
    _ sig: [Int8], _ a: [Double], _ covA: [Double],
    _ b: [Double], _ covB: [Double]
) throws -> UncertainResult {
    let dim = 1 << sig.count
    let square = dim * dim
    if a.count != dim { throw AlgebraError.invalid("a", 1, "the length must match") }
    if b.count != dim { throw AlgebraError.invalid("b", 3, "the length must match") }
    if covA.count != square {
        throw AlgebraError.invalid("covA", 2, "the length must match")
    }
    if covB.count != square {
        throw AlgebraError.invalid("covB", 4, "the length must match")
    }
    let holdSig = sig.isEmpty ? [Int8(0)] : sig
    var out = [Double](repeating: 0, count: max(dim, 1))
    var cov = [Double](repeating: 0, count: max(square, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code = holdSig.withUnsafeBufferPointer { sigP in
        a.withUnsafeBufferPointer { aP in
            covA.withUnsafeBufferPointer { caP in
                b.withUnsafeBufferPointer { bP in
                    covB.withUnsafeBufferPointer { cbP in
                        out.withUnsafeMutableBufferPointer { outP in
                            cov.withUnsafeMutableBufferPointer { covP in
                                rm_algebras_div_left_u(
                                    sigP.baseAddress!, sig.count,
                                    aP.baseAddress!, caP.baseAddress!,
                                    bP.baseAddress!, cbP.baseAddress!,
                                    outP.baseAddress!, covP.baseAddress!, detailP)
                            }
                        }
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return UncertainResult(
        value: Array(out.prefix(dim)), covariance: Array(cov.prefix(square)))
}

/// Evaluates a postfix expression (step codes as above) with covariance. inputs holds inpu...
public func evaluateU(
    _ sig: [Int8], _ steps: [Int32], _ inputs: [Double],
    _ covs: [Double], _ inputCount: Int
) throws -> UncertainResult {
    let dim = 1 << sig.count
    let square = dim * dim
    let holdSig = sig.isEmpty ? [Int8(0)] : sig
    let holdSteps = steps.isEmpty ? [Int32(0)] : steps
    let holdIn = inputs.isEmpty ? [0.0] : inputs
    let holdCov = covs.isEmpty ? [0.0] : covs
    var out = [Double](repeating: 0, count: max(dim, 1))
    var cov = [Double](repeating: 0, count: max(square, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code = holdSig.withUnsafeBufferPointer { sigP in
        holdSteps.withUnsafeBufferPointer { stepP in
            holdIn.withUnsafeBufferPointer { inP in
                holdCov.withUnsafeBufferPointer { covInP in
                    out.withUnsafeMutableBufferPointer { outP in
                        cov.withUnsafeMutableBufferPointer { covP in
                            rm_algebras_evaluate_u(
                                sigP.baseAddress!, sig.count,
                                stepP.baseAddress!, steps.count,
                                inP.baseAddress!, covInP.baseAddress!, inputCount,
                                outP.baseAddress!, covP.baseAddress!, detailP)
                        }
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return UncertainResult(
        value: Array(out.prefix(dim)), covariance: Array(cov.prefix(square)))
}

/// Octonion table product; table 0 doubling, 1 cycling; i, j in 0..7.
public func octonionTableProduct(_ table: Int32, _ i: Int, _ j: Int) throws -> BasisProduct {
    let signP = UnsafeMutablePointer<Int8>.allocate(capacity: 1)
    signP.initialize(to: 0)
    defer { signP.deinitialize(count: 1); signP.deallocate() }
    let indexP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    indexP.initialize(to: 0)
    defer { indexP.deinitialize(count: 1); indexP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = rm_algebras_octonion_table_product(table, i, j, signP, indexP, detailP)
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return BasisProduct(sign: signP.pointee, index: Int(indexP.pointee))
}

/// Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N =...
public func largeWorkLen(_ n: Int) throws -> Int {
    let outP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = rm_algebras_large_work_len(n, outP, detailP)
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Int(outP.pointee)
}

/// Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N =...
public func mulLarge(_ gammas: [Int8], _ a: [Double], _ b: [Double]) throws -> [Double] {
    var hold0 = gammas
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = b
    if hold2.isEmpty { hold2 = [0] }
    var out3 = [Double](repeating: 0, count: max(a.count, 1))
    let workCount = try largeWorkLen(a.count)
    var work = [Double](repeating: 0, count: max(workCount, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    work.withUnsafeMutableBufferPointer { p4 in
                        rm_algebras_mul_large(p0.baseAddress!, gammas.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, a.count, p4.baseAddress!, workCount, detailP)
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out3.prefix(a.count))
}

/// Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N =...
public func mulLarge(_ gammas: [Int8], _ a: [Float], _ b: [Float]) throws -> [Float] {
    var hold0 = gammas
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = b
    if hold2.isEmpty { hold2 = [0] }
    var out3 = [Float](repeating: 0, count: max(a.count, 1))
    let workCount = try largeWorkLen(a.count)
    var work = [Float](repeating: 0, count: max(workCount, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    work.withUnsafeMutableBufferPointer { p4 in
                        rm_algebras_mul_large_f32(p0.baseAddress!, gammas.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, a.count, p4.baseAddress!, workCount, detailP)
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out3.prefix(a.count))
}

/// Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N =...
public func mulLargeFast(_ gammas: [Int8], _ a: [Double], _ b: [Double]) throws -> [Double] {
    var hold0 = gammas
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = b
    if hold2.isEmpty { hold2 = [0] }
    var out3 = [Double](repeating: 0, count: max(a.count, 1))
    let workCount = try largeWorkLen(a.count)
    var work = [Double](repeating: 0, count: max(workCount, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    work.withUnsafeMutableBufferPointer { p4 in
                        rm_algebras_mul_large_fast(p0.baseAddress!, gammas.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, a.count, p4.baseAddress!, workCount, detailP)
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out3.prefix(a.count))
}

/// Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N =...
public func mulLargeFast(_ gammas: [Int8], _ a: [Float], _ b: [Float]) throws -> [Float] {
    var hold0 = gammas
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = b
    if hold2.isEmpty { hold2 = [0] }
    var out3 = [Float](repeating: 0, count: max(a.count, 1))
    let workCount = try largeWorkLen(a.count)
    var work = [Float](repeating: 0, count: max(workCount, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    work.withUnsafeMutableBufferPointer { p4 in
                        rm_algebras_mul_large_fast_f32(p0.baseAddress!, gammas.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, a.count, p4.baseAddress!, workCount, detailP)
                    }
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out3.prefix(a.count))
}

/// Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N =...
public func mulLargeDirect(_ gammas: [Int8], _ a: [Double], _ b: [Double]) throws -> [Double] {
    var hold0 = gammas
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = b
    if hold2.isEmpty { hold2 = [0] }
    var out3 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_mul_large_direct(p0.baseAddress!, gammas.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, a.count, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out3.prefix(a.count))
}

/// Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N =...
public func mulLargeDirect(_ gammas: [Int8], _ a: [Float], _ b: [Float]) throws -> [Float] {
    var hold0 = gammas
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = b
    if hold2.isEmpty { hold2 = [0] }
    var out3 = [Float](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_mul_large_direct_f32(p0.baseAddress!, gammas.count, p1.baseAddress!, a.count, p2.baseAddress!, b.count, p3.baseAddress!, a.count, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out3.prefix(a.count))
}

/// Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N =...
public func conjLarge(_ gammas: [Int8], _ a: [Double]) throws -> [Double] {
    var hold0 = gammas
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_conj_large(p0.baseAddress!, gammas.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count))
}

/// Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N =...
public func conjLarge(_ gammas: [Int8], _ a: [Float]) throws -> [Float] {
    var hold0 = gammas
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Float](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_conj_large_f32(p0.baseAddress!, gammas.count, p1.baseAddress!, a.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count))
}

/// Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N =...
public func normLarge(_ gammas: [Int8], _ a: [Double]) throws -> Double {
    var hold0 = gammas
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    let outP = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            rm_algebras_norm_large(p0.baseAddress!, gammas.count, p1.baseAddress!, a.count, outP, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N =...
public func normLarge(_ gammas: [Int8], _ a: [Float]) throws -> Float {
    var hold0 = gammas
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = a
    if hold1.isEmpty { hold1 = [0] }
    let outP = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            rm_algebras_norm_large_f32(p0.baseAddress!, gammas.count, p1.baseAddress!, a.count, outP, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N =...
public func largeFastMultiplicationCount(_ gammas: [Int8]) throws -> UInt64 {
    var hold0 = gammas
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<UInt64>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_large_fast_multiplication_count(p0.baseAddress!, gammas.count, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N =...
public func largeMultiplicationCount(_ gammas: [Int8]) throws -> UInt64 {
    var hold0 = gammas
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<UInt64>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_large_multiplication_count(p0.baseAddress!, gammas.count, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Call rm_algebras_is_hurwitz.
public func isHurwitz(_ x: [Int64]) throws -> Bool {
    if x.count != 4 {
        throw AlgebraError.invalid("x", 0,
            "the length must be 4", expected: 4, found: UInt64(x.count))
    }
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_is_hurwitz(p0.baseAddress!, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee != 0
}

/// Call rm_algebras_is_integral_octonion.
public func isIntegralOctonion(_ order: Int, _ x: [Int64]) throws -> Bool {
    if x.count != 8 {
        throw AlgebraError.invalid("x", 0,
            "the length must be 8", expected: 8, found: UInt64(x.count))
    }
    var hold0 = x
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_is_integral_octonion(order, p0.baseAddress!, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee != 0
}

/// Call rm_algebras_hurwitz_mul.
public func hurwitzMul(_ a: [Int64], _ b: [Int64]) throws -> [Int64] {
    if a.count != 4 {
        throw AlgebraError.invalid("a", 0,
            "the length must be 4", expected: 4, found: UInt64(a.count))
    }
    if b.count != 4 {
        throw AlgebraError.invalid("b", 1,
            "the length must be 4", expected: 4, found: UInt64(b.count))
    }
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = b
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Int64](repeating: 0, count: max(4, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_hurwitz_mul(p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out2
}

/// Call rm_algebras_hurwitz_norm.
public func hurwitzNorm(_ a: [Int64]) throws -> Int64 {
    if a.count != 4 {
        throw AlgebraError.invalid("a", 0,
            "the length must be 4", expected: 4, found: UInt64(a.count))
    }
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Int64>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_hurwitz_norm(p0.baseAddress!, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Call rm_algebras_integral_octonion_mul.
public func integralOctonionMul(_ order: Int, _ a: [Int64], _ b: [Int64]) throws -> [Int64] {
    if a.count != 8 {
        throw AlgebraError.invalid("a", 0,
            "the length must be 8", expected: 8, found: UInt64(a.count))
    }
    if b.count != 8 {
        throw AlgebraError.invalid("b", 1,
            "the length must be 8", expected: 8, found: UInt64(b.count))
    }
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = b
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Int64](repeating: 0, count: max(8, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_integral_octonion_mul(order, p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out2
}

/// Call rm_algebras_octonion_norm.
public func octonionNorm(_ order: Int, _ a: [Int64]) throws -> Int64 {
    if a.count != 8 {
        throw AlgebraError.invalid("a", 0,
            "the length must be 8", expected: 8, found: UInt64(a.count))
    }
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Int64>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_octonion_norm(order, p0.baseAddress!, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Call rm_algebras_hurwitz_count.
public func hurwitzCount(_ n: UInt64) throws -> UInt64 {
    let outP = UnsafeMutablePointer<UInt64>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = rm_algebras_hurwitz_count(n, outP, detailP)
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Call rm_algebras_octonion_count.
public func octonionCount(_ n: UInt64) throws -> UInt64 {
    let outP = UnsafeMutablePointer<UInt64>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = rm_algebras_octonion_count(n, outP, detailP)
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Call rm_algebras_hurwitz_for_each.
public func hurwitzForEach(_ n: UInt64) throws -> [[Int64]] {
    let box = CallbackBox(width: 4)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code = rm_algebras_hurwitz_for_each(n, elementCallback, ctx, detailP)
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return box.rows
}

/// Call rm_algebras_octonion_for_each.
public func octonionForEach(_ order: Int, _ n: UInt64) throws -> [[Int64]] {
    let box = CallbackBox(width: 8)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code = rm_algebras_octonion_for_each(
        order, n, elementCallback, ctx, detailP)
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return box.rows
}

/// Call rm_algebras_hurwitz_unit.
public func hurwitzUnit(_ index: Int) throws -> [Int64] {
    var out0 = [Int64](repeating: 0, count: max(4, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = out0.withUnsafeMutableBufferPointer { p0 in
        rm_algebras_hurwitz_unit(index, p0.baseAddress!, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out0
}

/// Call rm_algebras_octonion_unit.
public func octonionUnit(_ order: Int, _ index: Int) throws -> [Int64] {
    var out0 = [Int64](repeating: 0, count: max(8, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = out0.withUnsafeMutableBufferPointer { p0 in
        rm_algebras_octonion_unit(order, index, p0.baseAddress!, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out0
}

/// Call rm_algebras_hurwitz_nearest.
public func hurwitzNearest(_ p: [Double]) throws -> [Int64] {
    if p.count != 4 {
        throw AlgebraError.invalid("p", 0,
            "the length must be 4", expected: 4, found: UInt64(p.count))
    }
    var hold0 = p
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Int64](repeating: 0, count: max(4, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_hurwitz_nearest(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Call rm_algebras_hurwitz_nearest_exact.
public func hurwitzNearestExact(_ num: [Int64], _ den: [Int64]) throws -> [Int64] {
    if num.count != 4 {
        throw AlgebraError.invalid("num", 0,
            "the length must be 4", expected: 4, found: UInt64(num.count))
    }
    if den.count != 4 {
        throw AlgebraError.invalid("den", 1,
            "the length must be 4", expected: 4, found: UInt64(den.count))
    }
    var hold0 = num
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = den
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Int64](repeating: 0, count: max(4, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_hurwitz_nearest_exact(p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out2
}

/// Call rm_algebras_octonion_nearest.
public func octonionNearest(_ order: Int, _ p: [Double]) throws -> [Int64] {
    if p.count != 8 {
        throw AlgebraError.invalid("p", 0,
            "the length must be 8", expected: 8, found: UInt64(p.count))
    }
    var hold0 = p
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Int64](repeating: 0, count: max(8, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_octonion_nearest(order, p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Call rm_algebras_octonion_nearest_exact.
public func octonionNearestExact(_ order: Int, _ num: [Int64], _ den: [Int64]) throws -> [Int64] {
    if num.count != 8 {
        throw AlgebraError.invalid("num", 0,
            "the length must be 8", expected: 8, found: UInt64(num.count))
    }
    if den.count != 8 {
        throw AlgebraError.invalid("den", 1,
            "the length must be 8", expected: 8, found: UInt64(den.count))
    }
    var hold0 = num
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = den
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Int64](repeating: 0, count: max(8, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_octonion_nearest_exact(order, p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out2
}

/// Call rm_algebras_hurwitz_div_rem_right.
public func hurwitzDivRemRight(_ a: [Int64], _ b: [Int64]) throws -> DivRem {
    if a.count != 4 {
        throw AlgebraError.invalid("a", 0,
            "the length must be 4", expected: 4, found: UInt64(a.count))
    }
    if b.count != 4 {
        throw AlgebraError.invalid("b", 1,
            "the length must be 4", expected: 4, found: UInt64(b.count))
    }
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = b
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Int64](repeating: 0, count: max(4, 1))
    var out3 = [Int64](repeating: 0, count: max(4, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_hurwitz_div_rem_right(p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, p3.baseAddress!, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return DivRem(quotient: out2, remainder: out3)
}

/// Call rm_algebras_hurwitz_div_rem_left.
public func hurwitzDivRemLeft(_ a: [Int64], _ b: [Int64]) throws -> DivRem {
    if a.count != 4 {
        throw AlgebraError.invalid("a", 0,
            "the length must be 4", expected: 4, found: UInt64(a.count))
    }
    if b.count != 4 {
        throw AlgebraError.invalid("b", 1,
            "the length must be 4", expected: 4, found: UInt64(b.count))
    }
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = b
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Int64](repeating: 0, count: max(4, 1))
    var out3 = [Int64](repeating: 0, count: max(4, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_hurwitz_div_rem_left(p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, p3.baseAddress!, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return DivRem(quotient: out2, remainder: out3)
}

/// Call rm_algebras_octonion_div_rem_right.
public func octonionDivRemRight(_ order: Int, _ a: [Int64], _ b: [Int64]) throws -> DivRem {
    if a.count != 8 {
        throw AlgebraError.invalid("a", 0,
            "the length must be 8", expected: 8, found: UInt64(a.count))
    }
    if b.count != 8 {
        throw AlgebraError.invalid("b", 1,
            "the length must be 8", expected: 8, found: UInt64(b.count))
    }
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = b
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Int64](repeating: 0, count: max(8, 1))
    var out3 = [Int64](repeating: 0, count: max(8, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_octonion_div_rem_right(order, p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, p3.baseAddress!, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return DivRem(quotient: out2, remainder: out3)
}

/// Call rm_algebras_octonion_div_rem_left.
public func octonionDivRemLeft(_ order: Int, _ a: [Int64], _ b: [Int64]) throws -> DivRem {
    if a.count != 8 {
        throw AlgebraError.invalid("a", 0,
            "the length must be 8", expected: 8, found: UInt64(a.count))
    }
    if b.count != 8 {
        throw AlgebraError.invalid("b", 1,
            "the length must be 8", expected: 8, found: UInt64(b.count))
    }
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = b
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Int64](repeating: 0, count: max(8, 1))
    var out3 = [Int64](repeating: 0, count: max(8, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                out3.withUnsafeMutableBufferPointer { p3 in
                    rm_algebras_octonion_div_rem_left(order, p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, p3.baseAddress!, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return DivRem(quotient: out2, remainder: out3)
}

/// Zero divisors to dimension 64; side_code 0 is left, 1 is right; work holds at least zer...
public func zeroDivisorWorkLen(_ levels: Int) throws -> Int {
    let outP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = rm_algebras_zero_divisor_work_len(levels, outP, detailP)
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Int(outP.pointee)
}

/// Zero divisors to dimension 64; side_code 0 is left, 1 is right; work holds at least zer...
public func isZeroDivisorIn(_ sig: [Int8], _ sideCode: Int32, _ v: [Int64]) throws -> Int32 {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = v
    if hold1.isEmpty { hold1 = [0] }
    let workCount = try zeroDivisorWorkLen(sig.count)
    var work = [Int64](repeating: 0, count: max(workCount, 1))
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            work.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_is_zero_divisor_in(p0.baseAddress!, sig.count, sideCode, p1.baseAddress!, v.count, p2.baseAddress!, workCount, outP, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Zero divisors to dimension 64; side_code 0 is left, 1 is right; work holds at least zer...
public func isZeroDivisorFloatIn(_ sig: [Int8], _ sideCode: Int32, _ v: [Double]) throws -> Int32 {
    var hold0 = sig
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = v
    if hold1.isEmpty { hold1 = [0] }
    let workCount = try zeroDivisorWorkLen(sig.count)
    var work = [Double](repeating: 0, count: max(workCount, 1))
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            work.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_is_zero_divisor_float_in(p0.baseAddress!, sig.count, sideCode, p1.baseAddress!, v.count, p2.baseAddress!, workCount, outP, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Zero divisors to dimension 64; side_code 0 is left, 1 is right; work holds at least zer...
public func annihilatorIn(_ sig: [Int8], _ sideCode: Int32, _ v: [Int64]) throws -> [Int64] {
    let dim = 1 << sig.count
    let workCount = try zeroDivisorWorkLen(sig.count)
    var work = [Int64](repeating: 0, count: max(workCount, 1))
    var out = [Int64](repeating: 0, count: max(dim * dim, 1))
    let holdSig = sig.isEmpty ? [Int8(0)] : sig
    let holdV = v.isEmpty ? [0] : v
    let countP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    countP.initialize(to: 0)
    defer { countP.deinitialize(count: 1); countP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code = holdSig.withUnsafeBufferPointer { sigP in
        holdV.withUnsafeBufferPointer { vP in
            work.withUnsafeMutableBufferPointer { workP in
                out.withUnsafeMutableBufferPointer { outP in
                    rm_algebras_annihilator_in(
                        sigP.baseAddress!, sig.count, sideCode,
                        vP.baseAddress!, v.count, workP.baseAddress!, workCount,
                        outP.baseAddress!, dim * dim, countP, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out.prefix(countP.pointee * dim))
}

/// Zero divisors to dimension 64; side_code 0 is left, 1 is right; work holds at least zer...
public func annihilatorFloatIn(_ sig: [Int8], _ sideCode: Int32, _ v: [Double]) throws -> [Double] {
    let dim = 1 << sig.count
    let workCount = try zeroDivisorWorkLen(sig.count)
    var work = [Double](repeating: 0, count: max(workCount, 1))
    var out = [Double](repeating: 0, count: max(dim * dim, 1))
    let holdSig = sig.isEmpty ? [Int8(0)] : sig
    let holdV = v.isEmpty ? [0] : v
    let countP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    countP.initialize(to: 0)
    defer { countP.deinitialize(count: 1); countP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code = holdSig.withUnsafeBufferPointer { sigP in
        holdV.withUnsafeBufferPointer { vP in
            work.withUnsafeMutableBufferPointer { workP in
                out.withUnsafeMutableBufferPointer { outP in
                    rm_algebras_annihilator_float_in(
                        sigP.baseAddress!, sig.count, sideCode,
                        vP.baseAddress!, v.count, workP.baseAddress!, workCount,
                        outP.baseAddress!, dim * dim, countP, detailP)
                }
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out.prefix(countP.pointee * dim))
}

/// Zero divisors to dimension 64; side_code 0 is left, 1 is right; work holds at least zer...
public func twoTermZeroDivisorCount(_ levels: Int) throws -> ElementPlaneCount {
    let elementsP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    let planesP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    elementsP.initialize(to: 0)
    planesP.initialize(to: 0)
    defer {
        elementsP.deinitialize(count: 1); elementsP.deallocate()
        planesP.deinitialize(count: 1); planesP.deallocate()
    }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code = rm_algebras_two_term_zero_divisor_count(
        levels, elementsP, planesP, detailP)
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return ElementPlaneCount(elements: elementsP.pointee, planes: planesP.pointee)
}

/// Zero divisors to dimension 64; side_code 0 is left, 1 is right; work holds at least zer...
public func twoTermZeroDivisorPlanes(_ levels: Int) throws -> [[UInt8]] {
    let countP = UnsafeMutablePointer<Int>.allocate(capacity: 1)
    countP.initialize(to: 0)
    defer { countP.deinitialize(count: 1); countP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    var dummy = [UInt8](repeating: 0, count: 2)
    let probe = dummy.withUnsafeMutableBufferPointer { outP in
        rm_algebras_two_term_zero_divisor_planes(
            levels, outP.baseAddress!, 0, countP, detailP)
    }
    try AlgebraError.throwIfNeeded(probe, detailP.pointee)
    let total = countP.pointee
    if total == 0 { return [] }
    var raw = [UInt8](repeating: 0, count: total * 2)
    let code = raw.withUnsafeMutableBufferPointer { outP in
        rm_algebras_two_term_zero_divisor_planes(
            levels, outP.baseAddress!, total, countP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    var rows: [[UInt8]] = []
    var index = 0
    while index < total {
        rows.append([raw[index * 2], raw[index * 2 + 1]])
        index += 1
    }
    return rows
}

/// Zero divisors to dimension 64; side_code 0 is left, 1 is right; work holds at least zer...
public func annihilatorAngles(_ v: [Double], _ u: [Double]) throws -> [Double] {
    var hold0 = v
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = u
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(v.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_annihilator_angles(p0.baseAddress!, v.count, p1.baseAddress!, u.count, p2.baseAddress!, v.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(v.count))
}

/// Zero divisors to dimension 64; side_code 0 is left, 1 is right; work holds at least zer...
public func zeroDivisorFromOctonions(_ a: [Double], _ b: [Double]) throws -> [Double] {
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = b
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(a.count, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_zero_divisor_from_octonions(p0.baseAddress!, a.count, p1.baseAddress!, b.count, p2.baseAddress!, a.count, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return Array(out2.prefix(a.count))
}

/// Octonion symmetries; the _i64 functions are exact.
public func derivationMatrix(_ a: [Double], _ b: [Double]) throws -> [Double] {
    if a.count != 8 {
        throw AlgebraError.invalid("a", 0,
            "the length must be 8", expected: 8, found: UInt64(a.count))
    }
    if b.count != 8 {
        throw AlgebraError.invalid("b", 1,
            "the length must be 8", expected: 8, found: UInt64(b.count))
    }
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = b
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Double](repeating: 0, count: max(64, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_derivation_matrix(p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out2
}

/// Octonion symmetries; the _i64 functions are exact.
public func isDerivation(_ m: [Double]) throws -> Bool {
    if m.count != 64 {
        throw AlgebraError.invalid("m", 0,
            "the length must be 64", expected: 64, found: UInt64(m.count))
    }
    var hold0 = m
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_is_derivation(p0.baseAddress!, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee != 0
}

/// Octonion symmetries; the _i64 functions are exact.
public func isAutomorphism(_ m: [Double]) throws -> Bool {
    if m.count != 64 {
        throw AlgebraError.invalid("m", 0,
            "the length must be 64", expected: 64, found: UInt64(m.count))
    }
    var hold0 = m
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_is_automorphism(p0.baseAddress!, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee != 0
}

/// Octonion symmetries; the _i64 functions are exact.
public func derivationBasis() throws -> [Double] {
    var out0 = [Double](repeating: 0, count: max(896, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = out0.withUnsafeMutableBufferPointer { p0 in
        rm_algebras_derivation_basis(p0.baseAddress!, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out0
}

/// Octonion symmetries; the _i64 functions are exact.
public func automorphismFromTriple(_ u: [Double]) throws -> [Double] {
    if u.count != 24 {
        throw AlgebraError.invalid("u", 0,
            "the length must be 24", expected: 24, found: UInt64(u.count))
    }
    var hold0 = u
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(64, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_automorphism_from_triple(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Octonion symmetries; the _i64 functions are exact.
public func trialityMatrices(_ u: [Double]) throws -> [Double] {
    if u.count != 8 {
        throw AlgebraError.invalid("u", 0,
            "the length must be 8", expected: 8, found: UInt64(u.count))
    }
    var hold0 = u
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(192, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_triality_matrices(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Octonion symmetries; the _i64 functions are exact.
public func trialityIdentityHolds(_ u: [Double], _ x: [Double], _ y: [Double]) throws -> Bool {
    if u.count != 8 {
        throw AlgebraError.invalid("u", 0,
            "the length must be 8", expected: 8, found: UInt64(u.count))
    }
    if x.count != 8 {
        throw AlgebraError.invalid("x", 1,
            "the length must be 8", expected: 8, found: UInt64(x.count))
    }
    if y.count != 8 {
        throw AlgebraError.invalid("y", 2,
            "the length must be 8", expected: 8, found: UInt64(y.count))
    }
    var hold0 = u
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = x
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = y
    if hold2.isEmpty { hold2 = [0] }
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                rm_algebras_triality_identity_holds(p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, outP, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee != 0
}

/// Octonion symmetries; the _i64 functions are exact.
public func derivationMatrixI64(_ a: [Int64], _ b: [Int64]) throws -> [Int64] {
    if a.count != 8 {
        throw AlgebraError.invalid("a", 0,
            "the length must be 8", expected: 8, found: UInt64(a.count))
    }
    if b.count != 8 {
        throw AlgebraError.invalid("b", 1,
            "the length must be 8", expected: 8, found: UInt64(b.count))
    }
    var hold0 = a
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = b
    if hold1.isEmpty { hold1 = [0] }
    var out2 = [Int64](repeating: 0, count: max(64, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            out2.withUnsafeMutableBufferPointer { p2 in
                rm_algebras_derivation_matrix_i64(p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out2
}

/// Octonion symmetries; the _i64 functions are exact.
public func isDerivationI64(_ m: [Int64]) throws -> Bool {
    if m.count != 64 {
        throw AlgebraError.invalid("m", 0,
            "the length must be 64", expected: 64, found: UInt64(m.count))
    }
    var hold0 = m
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_is_derivation_i64(p0.baseAddress!, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee != 0
}

/// Octonion symmetries; the _i64 functions are exact.
public func isAutomorphismI64(_ m: [Int64]) throws -> Bool {
    if m.count != 64 {
        throw AlgebraError.invalid("m", 0,
            "the length must be 64", expected: 64, found: UInt64(m.count))
    }
    var hold0 = m
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_is_automorphism_i64(p0.baseAddress!, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee != 0
}

/// Octonion symmetries; the _i64 functions are exact.
public func derivationBasisI64() throws -> [Int64] {
    var out0 = [Int64](repeating: 0, count: max(896, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = out0.withUnsafeMutableBufferPointer { p0 in
        rm_algebras_derivation_basis_i64(p0.baseAddress!, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out0
}

/// Octonion symmetries; the _i64 functions are exact.
public func automorphismFromTripleI64(_ u: [Int64]) throws -> [Int64] {
    if u.count != 24 {
        throw AlgebraError.invalid("u", 0,
            "the length must be 24", expected: 24, found: UInt64(u.count))
    }
    var hold0 = u
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Int64](repeating: 0, count: max(64, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_automorphism_from_triple_i64(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Octonion symmetries; the _i64 functions are exact.
public func trialityMatricesI64(_ u: [Int64]) throws -> [Int64] {
    if u.count != 8 {
        throw AlgebraError.invalid("u", 0,
            "the length must be 8", expected: 8, found: UInt64(u.count))
    }
    var hold0 = u
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Int64](repeating: 0, count: max(192, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_triality_matrices_i64(p0.baseAddress!, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Octonion symmetries; the _i64 functions are exact.
public func trialityIdentityHoldsI64(_ u: [Int64], _ x: [Int64], _ y: [Int64]) throws -> Bool {
    if u.count != 8 {
        throw AlgebraError.invalid("u", 0,
            "the length must be 8", expected: 8, found: UInt64(u.count))
    }
    if x.count != 8 {
        throw AlgebraError.invalid("x", 1,
            "the length must be 8", expected: 8, found: UInt64(x.count))
    }
    if y.count != 8 {
        throw AlgebraError.invalid("y", 2,
            "the length must be 8", expected: 8, found: UInt64(y.count))
    }
    var hold0 = u
    if hold0.isEmpty { hold0 = [0] }
    var hold1 = x
    if hold1.isEmpty { hold1 = [0] }
    var hold2 = y
    if hold2.isEmpty { hold2 = [0] }
    let outP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        hold1.withUnsafeBufferPointer { p1 in
            hold2.withUnsafeBufferPointer { p2 in
                rm_algebras_triality_identity_holds_i64(p0.baseAddress!, p1.baseAddress!, p2.baseAddress!, outP, detailP)
            }
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee != 0
}

/// Octonion symmetries; the _i64 functions are exact.
public func derivationDefect(_ m: [Double]) throws -> Double {
    if m.count != 64 {
        throw AlgebraError.invalid("m", 0,
            "the length must be 64", expected: 64, found: UInt64(m.count))
    }
    var hold0 = m
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_derivation_defect(p0.baseAddress!, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Octonion symmetries; the _i64 functions are exact.
public func automorphismDefect(_ m: [Double]) throws -> Double {
    if m.count != 64 {
        throw AlgebraError.invalid("m", 0,
            "the length must be 64", expected: 64, found: UInt64(m.count))
    }
    var hold0 = m
    if hold0.isEmpty { hold0 = [0] }
    let outP = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    outP.initialize(to: 0)
    defer { outP.deinitialize(count: 1); outP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        rm_algebras_automorphism_defect(p0.baseAddress!, outP, detailP)
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return outP.pointee
}

/// Octonion symmetries; the _i64 functions are exact.
public func automorphismFromTripleFloat(_ u: [Double], _ tol: Double) throws -> [Double] {
    if u.count != 24 {
        throw AlgebraError.invalid("u", 0,
            "the length must be 24", expected: 24, found: UInt64(u.count))
    }
    var hold0 = u
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(64, 1))
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_automorphism_from_triple_float(p0.baseAddress!, tol, p1.baseAddress!, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return out1
}

/// Octonion symmetries; the _i64 functions are exact.
public func expDerivation(_ d: [Double]) throws -> expDerivationResult {
    if d.count != 64 {
        throw AlgebraError.invalid("d", 0,
            "the length must be 64", expected: 64, found: UInt64(d.count))
    }
    var hold0 = d
    if hold0.isEmpty { hold0 = [0] }
    var out1 = [Double](repeating: 0, count: max(64, 1))
    let outDefectP = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    outDefectP.initialize(to: 0)
    defer { outDefectP.deinitialize(count: 1); outDefectP.deallocate() }
    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)
    detailP.initialize(to: RmAlgebrasErrorDetail())
    defer { detailP.deinitialize(count: 1); detailP.deallocate() }
    let code: Int32 = hold0.withUnsafeBufferPointer { p0 in
        out1.withUnsafeMutableBufferPointer { p1 in
            rm_algebras_exp_derivation(p0.baseAddress!, p1.baseAddress!, outDefectP, detailP)
        }
    }
    try AlgebraError.throwIfNeeded(code, detailP.pointee)
    return expDerivationResult(outM: out1, outDefect: outDefectP.pointee)
}

/// Float form. A result that does not fit in Float has no value.
public func mul(_ sig: [Int8], _ a: [Float], _ b: [Float]) throws -> [Float] {
    let wide = try mul(sig, a.map { Double($0) }, b.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func conj(_ sig: [Int8], _ a: [Float]) throws -> [Float] {
    let wide = try conj(sig, a.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func inverse(_ sig: [Int8], _ a: [Float]) throws -> [Float] {
    let wide = try inverse(sig, a.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func divRight(_ sig: [Int8], _ a: [Float], _ b: [Float]) throws -> [Float] {
    let wide = try divRight(sig, a.map { Double($0) }, b.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func divLeft(_ sig: [Int8], _ a: [Float], _ b: [Float]) throws -> [Float] {
    let wide = try divLeft(sig, a.map { Double($0) }, b.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func commutator(_ sig: [Int8], _ a: [Float], _ b: [Float]) throws -> [Float] {
    let wide = try commutator(sig, a.map { Double($0) }, b.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func associator(_ sig: [Int8], _ a: [Float], _ b: [Float], _ c: [Float]) throws -> [Float] {
    let wide = try associator(sig, a.map { Double($0) }, b.map { Double($0) }, c.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func moufangLeft(_ sig: [Int8], _ x: [Float], _ y: [Float], _ z: [Float]) throws -> [Float] {
    let wide = try moufangLeft(sig, x.map { Double($0) }, y.map { Double($0) }, z.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func moufangRight(_ sig: [Int8], _ x: [Float], _ y: [Float], _ z: [Float]) throws -> [Float] {
    let wide = try moufangRight(sig, x.map { Double($0) }, y.map { Double($0) }, z.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func moufangMiddle(_ sig: [Int8], _ x: [Float], _ y: [Float], _ z: [Float]) throws -> [Float] {
    let wide = try moufangMiddle(sig, x.map { Double($0) }, y.map { Double($0) }, z.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func norm(_ sig: [Int8], _ a: [Float]) throws -> Float {
    if a.contains(where: { $0.isFinite && $0.magnitude > Float.greatestFiniteMagnitude.squareRoot() }) {
        throw AlgebraError.notFinite()
    }
    let wide = try norm(sig, a.map { Double($0) })
    return try floatValue(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualSin(_ x: [Float]) throws -> [Float] {
    let wide = try dualSin(x.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualCos(_ x: [Float]) throws -> [Float] {
    let wide = try dualCos(x.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualTan(_ x: [Float]) throws -> [Float] {
    let wide = try dualTan(x.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualSinh(_ x: [Float]) throws -> [Float] {
    let wide = try dualSinh(x.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualCosh(_ x: [Float]) throws -> [Float] {
    let wide = try dualCosh(x.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualTanh(_ x: [Float]) throws -> [Float] {
    let wide = try dualTanh(x.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualAtan(_ x: [Float]) throws -> [Float] {
    let wide = try dualAtan(x.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualSqrt(_ x: [Float]) throws -> [Float] {
    let wide = try dualSqrt(x.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualPowf(_ x: [Float], _ p: Float) throws -> [Float] {
    let wide = try dualPowf(x.map { Double($0) }, Double(p))
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualAsin(_ x: [Float]) throws -> [Float] {
    let wide = try dualAsin(x.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualAcos(_ x: [Float]) throws -> [Float] {
    let wide = try dualAcos(x.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualAsinh(_ x: [Float]) throws -> [Float] {
    let wide = try dualAsinh(x.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualAcosh(_ x: [Float]) throws -> [Float] {
    let wide = try dualAcosh(x.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualAtanh(_ x: [Float]) throws -> [Float] {
    let wide = try dualAtanh(x.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualExpM1(_ x: [Float]) throws -> [Float] {
    let wide = try dualExpM1(x.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func dualLn1p(_ x: [Float]) throws -> [Float] {
    let wide = try dualLn1p(x.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func exp(_ sig: [Int8], _ a: [Float]) throws -> [Float] {
    let wide = try exp(sig, a.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func ln(_ sig: [Int8], _ a: [Float]) throws -> [Float] {
    let wide = try ln(sig, a.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func powf(_ sig: [Int8], _ a: [Float], _ p: Float) throws -> [Float] {
    let wide = try powf(sig, a.map { Double($0) }, Double(p))
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func sin(_ sig: [Int8], _ a: [Float]) throws -> [Float] {
    let wide = try sin(sig, a.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func cos(_ sig: [Int8], _ a: [Float]) throws -> [Float] {
    let wide = try cos(sig, a.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func sinh(_ sig: [Int8], _ a: [Float]) throws -> [Float] {
    let wide = try sinh(sig, a.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func cosh(_ sig: [Int8], _ a: [Float]) throws -> [Float] {
    let wide = try cosh(sig, a.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func leftMulMatrix(_ sig: [Int8], _ a: [Float]) throws -> [Float] {
    let wide = try leftMulMatrix(sig, a.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func rightMulMatrix(_ sig: [Int8], _ a: [Float]) throws -> [Float] {
    let wide = try rightMulMatrix(sig, a.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func cross7(_ u: [Float], _ v: [Float]) throws -> [Float] {
    let wide = try cross7(u.map { Double($0) }, v.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func isZeroDivisorPair(_ sig: [Int8], _ a: [Float], _ b: [Float]) throws -> Bool {
    let wide = try isZeroDivisorPair(sig, a.map { Double($0) }, b.map { Double($0) })
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func splitPolar(_ z: [Float]) throws -> [Float] {
    let wide = try splitPolar(z.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func toNullBasis(_ z: [Float]) throws -> [Float] {
    let wide = try toNullBasis(z.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func fromNullBasis(_ p: [Float]) throws -> [Float] {
    let wide = try fromNullBasis(p.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func splitSqrt(_ z: [Float]) throws -> [Float] {
    let wide = try splitSqrt(z.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func splitSin(_ z: [Float]) throws -> [Float] {
    let wide = try splitSin(z.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func splitCos(_ z: [Float]) throws -> [Float] {
    let wide = try splitCos(z.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func splitQuaternionToMatrix(_ q: [Float]) throws -> [Float] {
    let wide = try splitQuaternionToMatrix(q.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func splitQuaternionFromMatrix(_ m: [Float]) throws -> [Float] {
    let wide = try splitQuaternionFromMatrix(m.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func splitFromPolar(_ rho: Float, _ phi: Float) throws -> [Float] {
    let wide = try splitFromPolar(Double(rho), Double(phi))
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func splitQuaternionKind(_ q: [Float]) throws -> Int8 {
    if q.contains(where: { $0.isFinite && $0.magnitude > Float.greatestFiniteMagnitude.squareRoot() }) {
        throw AlgebraError.notFinite()
    }
    let wide = try splitQuaternionKind(q.map { Double($0) })
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func quaternionMul(_ a: [Float], _ b: [Float]) throws -> [Float] {
    let wide = try quaternionMul(a.map { Double($0) }, b.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func octonionMul(_ a: [Float], _ b: [Float]) throws -> [Float] {
    let wide = try octonionMul(a.map { Double($0) }, b.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func splitOctonionMul(_ a: [Float], _ b: [Float]) throws -> [Float] {
    let wide = try splitOctonionMul(a.map { Double($0) }, b.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func rotate(_ q: [Float], _ v: [Float]) throws -> [Float] {
    let wide = try rotate(q.map { Double($0) }, v.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func rotationToMatrix(_ q: [Float]) throws -> [Float] {
    let wide = try rotationToMatrix(q.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func fromAxisAngle(_ axis: [Float], _ angle: Float) throws -> [Float] {
    let wide = try fromAxisAngle(axis.map { Double($0) }, Double(angle))
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func angleBetween(_ a: [Float], _ b: [Float]) throws -> Float {
    let wide = try angleBetween(a.map { Double($0) }, b.map { Double($0) })
    return try floatValue(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func slerp(_ a: [Float], _ b: [Float], _ t: Float) throws -> [Float] {
    let wide = try slerp(a.map { Double($0) }, b.map { Double($0) }, Double(t))
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func rotateU(_ q: [Float], _ cq: [Float], _ v: [Float], _ cv: [Float]) throws -> UncertainResult {
    let wide = try rotateU(q.map { Double($0) }, cq.map { Double($0) }, v.map { Double($0) }, cv.map { Double($0) })
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func composeU(_ a: [Float], _ ca: [Float], _ b: [Float], _ cb: [Float]) throws -> UncertainResult {
    let wide = try composeU(a.map { Double($0) }, ca.map { Double($0) }, b.map { Double($0) }, cb.map { Double($0) })
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func inverseRotationU(_ q: [Float], _ cq: [Float]) throws -> UncertainResult {
    let wide = try inverseRotationU(q.map { Double($0) }, cq.map { Double($0) })
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func rotationFromMatrix(_ matrix: [Float]) throws -> [Float] {
    let wide = try rotationFromMatrix(matrix.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func toAxisAngle(_ q: [Float]) throws -> toAxisAngleResult {
    let wide = try toAxisAngle(q.map { Double($0) })
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func fromRotationVector(_ vector: [Float]) throws -> [Float] {
    let wide = try fromRotationVector(vector.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func toRotationVector(_ q: [Float]) throws -> [Float] {
    let wide = try toRotationVector(q.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func fromEuler(_ angles: [Float], _ order: Int32) throws -> [Float] {
    let wide = try fromEuler(angles.map { Double($0) }, order)
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func toEuler(_ q: [Float], _ order: Int32) throws -> toEulerResult {
    let wide = try toEuler(q.map { Double($0) }, order)
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func meanRotation(_ quaternions: [Float], _ weights: [Float]) throws -> [Float] {
    let wide = try meanRotation(quaternions.map { Double($0) }, weights.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func mulU(_ sig: [Int8], _ a: [Float], _ covA: [Float], _ b: [Float], _ covB: [Float]) throws -> UncertainResult {
    let wide = try mulU(sig, a.map { Double($0) }, covA.map { Double($0) }, b.map { Double($0) }, covB.map { Double($0) })
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func divRightU(_ sig: [Int8], _ a: [Float], _ covA: [Float], _ b: [Float], _ covB: [Float]) throws -> UncertainResult {
    let wide = try divRightU(sig, a.map { Double($0) }, covA.map { Double($0) }, b.map { Double($0) }, covB.map { Double($0) })
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func divLeftU(_ sig: [Int8], _ a: [Float], _ covA: [Float], _ b: [Float], _ covB: [Float]) throws -> UncertainResult {
    let wide = try divLeftU(sig, a.map { Double($0) }, covA.map { Double($0) }, b.map { Double($0) }, covB.map { Double($0) })
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func evaluateU(_ sig: [Int8], _ steps: [Int32], _ inputs: [Float], _ covs: [Float], _ inputCount: Int) throws -> UncertainResult {
    let wide = try evaluateU(sig, steps, inputs.map { Double($0) }, covs.map { Double($0) }, inputCount)
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func hurwitzNearest(_ p: [Float]) throws -> [Int64] {
    let wide = try hurwitzNearest(p.map { Double($0) })
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func octonionNearest(_ order: Int, _ p: [Float]) throws -> [Int64] {
    let wide = try octonionNearest(order, p.map { Double($0) })
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func isZeroDivisorFloatIn(_ sig: [Int8], _ sideCode: Int32, _ v: [Float]) throws -> Int32 {
    let wide = try isZeroDivisorFloatIn(sig, sideCode, v.map { Double($0) })
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func annihilatorFloatIn(_ sig: [Int8], _ sideCode: Int32, _ v: [Float]) throws -> [Float] {
    let wide = try annihilatorFloatIn(sig, sideCode, v.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func annihilatorAngles(_ v: [Float], _ u: [Float]) throws -> [Float] {
    let wide = try annihilatorAngles(v.map { Double($0) }, u.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func zeroDivisorFromOctonions(_ a: [Float], _ b: [Float]) throws -> [Float] {
    let wide = try zeroDivisorFromOctonions(a.map { Double($0) }, b.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func derivationMatrix(_ a: [Float], _ b: [Float]) throws -> [Float] {
    let wide = try derivationMatrix(a.map { Double($0) }, b.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func isDerivation(_ m: [Float]) throws -> Bool {
    let wide = try isDerivation(m.map { Double($0) })
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func isAutomorphism(_ m: [Float]) throws -> Bool {
    let wide = try isAutomorphism(m.map { Double($0) })
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func automorphismFromTriple(_ u: [Float]) throws -> [Float] {
    let wide = try automorphismFromTriple(u.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func trialityMatrices(_ u: [Float]) throws -> [Float] {
    let wide = try trialityMatrices(u.map { Double($0) })
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func trialityIdentityHolds(_ u: [Float], _ x: [Float], _ y: [Float]) throws -> Bool {
    let wide = try trialityIdentityHolds(u.map { Double($0) }, x.map { Double($0) }, y.map { Double($0) })
    return wide
}

/// Float form. A result that does not fit in Float has no value.
public func derivationDefect(_ m: [Float]) throws -> Float {
    let wide = try derivationDefect(m.map { Double($0) })
    return try floatValue(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func automorphismDefect(_ m: [Float]) throws -> Float {
    let wide = try automorphismDefect(m.map { Double($0) })
    return try floatValue(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func automorphismFromTripleFloat(_ u: [Float], _ tol: Float) throws -> [Float] {
    let wide = try automorphismFromTripleFloat(u.map { Double($0) }, Double(tol))
    return try floatValues(wide)
}

/// Float form. A result that does not fit in Float has no value.
public func expDerivation(_ d: [Float]) throws -> expDerivationResult {
    let wide = try expDerivation(d.map { Double($0) })
    return wide
}

