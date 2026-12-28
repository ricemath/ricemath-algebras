import RiceMathAlgebras

let product = try mul([-1], [1.0, 2.0], [3.0, 4.0])
print("(1 + 2i)(3 + 4i) = \(product)")
do {
    _ = try inverse([-1], [0.0, 0.0])
} catch let error as AlgebraError {
    print("kind: \(error.kind)")
    print("message: \(error.message)")
}
