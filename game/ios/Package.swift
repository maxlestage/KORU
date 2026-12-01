// swift-tools-version:6.0
// KoruKit: the iOS layer of KORU, in Swift, around the game logic written in Rust.
// KoruFFI.xcframework is built from game/ffi by game/ios/build-xcframework.sh (CI).
import PackageDescription

let package = Package(
    name: "KoruKit",
    platforms: [.iOS(.v17), .macOS(.v14)],
    products: [
        .library(name: "KoruKit", targets: ["KoruKit"]),
    ],
    targets: [
        .binaryTarget(name: "KoruFFI", path: "KoruFFI.xcframework"),
        .target(name: "KoruKit", dependencies: ["KoruFFI"]),
        .testTarget(name: "KoruKitTests", dependencies: ["KoruKit"]),
    ]
)
