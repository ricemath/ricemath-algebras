import Foundation
import XCTest
import RiceMathAlgebras

/// Four threads call the library at the same time.
final class ThreadsTests: XCTestCase {
    func testFourThreadsMatchOneThread() throws {
        let sig: [Int8] = [-1, -1, -1]
        let left: [Double] = [1, 2, 3, 4, 5, 6, 7, 8]
        let right: [Double] = [0.5, -1, 2, -0.25, 1, 0, 3, -2]
        let angle: [Double] = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8]
        let wantMul = try mul(sig, left, right)
        let wantExp = try exp(sig, angle)
        let box = ProblemBox()
        let group = DispatchGroup()
        for _ in 0 ..< 4 {
            group.enter()
            Thread {
                for _ in 0 ..< 40 {
                    do {
                        let gotMul = try mul(sig, left, right)
                        box.note(gotMul == wantMul, "mul in a thread")
                        let gotExp = try exp(sig, angle)
                        box.note(gotExp == wantExp, "exp in a thread")
                    } catch {
                        box.note(false, "a thread call threw \(error)")
                    }
                }
                group.leave()
            }.start()
        }
        group.wait()
        let failed = box.failed
        XCTAssertTrue(failed.isEmpty, failed.joined(separator: ", "))
    }
}

/// The lock guards the problem list shared by the four threads.
final class ProblemBox: @unchecked Sendable {
    private let lock = NSLock()
    private var problems: [String] = []

    func note(_ ok: Bool, _ message: String) {
        if ok {
            return
        }
        lock.lock()
        problems.append(message)
        lock.unlock()
    }

    var failed: [String] {
        lock.lock()
        defer { lock.unlock() }
        return problems
    }
}
