// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "MiseAppleKit",
    defaultLocalization: "en",
    platforms: [
        .iOS(.v16),
        .macOS(.v13),
    ],
    products: [
        .library(
            name: "MiseAppleKit",
            targets: ["MiseAppleKit"]
        ),
    ],
    targets: [
        .target(
            name: "MiseAppleKit",
            path: "Sources/MiseAppleKit",
            resources: [
                .process("Resources"),
            ]
        ),
        .testTarget(name: "MiseAppleKitTests", dependencies: ["MiseAppleKit"]),
    ]
)
