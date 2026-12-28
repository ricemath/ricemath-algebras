import XCTest
import RiceMathAlgebras

/// Failed calls throw AlgebraError with the kind and the detail fields.
final class ErrorsTests: XCTestCase {
    func testWrongLengthNamesTheField() {
        do {
            _ = try mul([-1], [1.0], [1.0, 2.0])
            XCTFail("a wrong length is rejected")
        } catch let error as AlgebraError {
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.field, "a")
            XCTAssertGreaterThanOrEqual(error.position, 0)
            XCTAssertFalse(error.message.isEmpty)
        } catch {
            XCTFail("unexpected error \(error)")
        }
    }

    func testNanIsInvalid() {
        do {
            _ = try commutator([-1], [1.0, 2.0], [Double.nan, 1.0])
            XCTFail("NaN is rejected")
        } catch let error as AlgebraError {
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.field, "b")
        } catch {
            XCTFail("unexpected error \(error)")
        }
    }

    func testInverseOfZeroHasNoValue() {
        do {
            _ = try inverse([], [0.0])
            XCTFail("the inverse of zero has no value")
        } catch let error as AlgebraError {
            XCTAssertEqual(error.kind, .noValue)
            XCTAssertEqual(error.message, "noValue: the element is 0")
        } catch {
            XCTFail("unexpected error \(error)")
        }
    }

    func testShortCross7ReportsTheFoundLength() {
        do {
            _ = try cross7(Array(repeating: 0.0, count: 6), Array(repeating: 0.0, count: 7))
            XCTFail("a short cross7 input is rejected")
        } catch let error as AlgebraError {
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.found, 6)
        } catch {
            XCTFail("unexpected error \(error)")
        }
    }

    func testIndexOutOfRangeAndALaterCall() throws {
        do {
            _ = try basisProduct([], 5, 0)
            XCTFail("an index out of range is rejected")
        } catch let error as AlgebraError {
            XCTAssertEqual(error.kind, .invalidInput)
        } catch {
            XCTFail("unexpected error \(error)")
        }
        let product = try mul([-1], [1.0, 2.0], [3.0, 4.0])
        XCTAssertEqual(product, [-5.0, 10.0])
        let basis = try basisProduct([-1], 1, 1)
        XCTAssertEqual(basis.sign, -1)
        XCTAssertEqual(basis.index, 0)
        XCTAssertFalse(version().isEmpty)
    }
}
