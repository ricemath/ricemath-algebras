// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathAlgebras",
    products: [
        .library(name: "RiceMathAlgebras", targets: ["RiceMathAlgebras"]),
        .executable(name: "RiceMathAlgebrasExample", targets: ["RiceMathAlgebrasExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathAlgebras"),
        .target(
            name: "RiceMathAlgebras",
            dependencies: ["CRiceMathAlgebras"],
            swiftSettings: [.swiftLanguageMode(.v6)]
        ),
        .executableTarget(
            name: "RiceMathAlgebrasExample",
            dependencies: ["RiceMathAlgebras"],
            path: "Sources/RiceMathAlgebrasExample",
            swiftSettings: [.swiftLanguageMode(.v6)]
        ),
        .testTarget(
            name: "RiceMathAlgebrasTests",
            dependencies: ["RiceMathAlgebras"],
            path: "tests/RiceMathAlgebrasTests",
            swiftSettings: [.swiftLanguageMode(.v6)]
        ),
    ]
)
