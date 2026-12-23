// swift-tools-version:6.0
import PackageDescription

let root = Context.packageDirectory

let package = Package(
    name: "UzSTT",
    platforms: [.macOS(.v14)],
    dependencies: [
        // updates of the released app; nothing is checked until app/release.conf is filled in
        .package(url: "https://github.com/sparkle-project/Sparkle", from: "2.11.0"),
    ],
    targets: [
        .target(name: "CUzSTT", path: "Sources/CUzSTT"),
        // Logic without audio, models or UI, so that it can be tested.
        .target(name: "DictationCore", path: "Sources/DictationCore"),
        .testTarget(name: "DictationCoreTests", dependencies: ["DictationCore"], path: "Tests/DictationCoreTests"),
        .executableTarget(
            name: "UzSTT",
            dependencies: ["CUzSTT", "DictationCore", .product(name: "Sparkle", package: "Sparkle")],
            path: "Sources/UzSTT",
            linkerSettings: [
                // the Rust engine: `cargo build --release` first (build.sh does)
                .unsafeFlags(["-L\(root)/../target/release", "-luzstt",
                              "-Xlinker", "-rpath", "-Xlinker", "@executable_path/../Frameworks"]),
            ]
        ),
    ],
    swiftLanguageModes: [.v5]
)
