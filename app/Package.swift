// swift-tools-version:6.0
import PackageDescription

let root = Context.packageDirectory

let package = Package(
    name: "Bayon",
    platforms: [.macOS(.v14)],
    dependencies: [
        // updates of the released app; nothing is checked until app/release.conf is filled in
        .package(url: "https://github.com/sparkle-project/Sparkle", from: "2.11.0"),
    ],
    targets: [
        .target(name: "CBayon", path: "Sources/CBayon"),
        // Logic without audio, models or UI, so that it can be tested.
        .target(name: "DictationCore", path: "Sources/DictationCore"),
        // The optional larger recognizer (Core ML) and its download.
        .target(name: "Accurate", path: "Sources/Accurate"),
        .testTarget(name: "AccurateTests", dependencies: ["Accurate"], path: "Tests/AccurateTests"),
        .testTarget(name: "DictationCoreTests", dependencies: ["DictationCore"], path: "Tests/DictationCoreTests"),
        .executableTarget(
            name: "Bayon",
            dependencies: ["Accurate", "CBayon", "DictationCore", .product(name: "Sparkle", package: "Sparkle")],
            path: "Sources/Bayon",
            linkerSettings: [
                // the Rust engine: `cargo build --release` first (build.sh does)
                .unsafeFlags(["-L\(root)/../target/release", "-lbayon",
                              "-Xlinker", "-rpath", "-Xlinker", "@executable_path/../Frameworks"]),
            ]
        ),
    ],
    swiftLanguageModes: [.v5]
)
