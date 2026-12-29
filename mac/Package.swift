// swift-tools-version: 6.2

import PackageDescription

let mainActor: [SwiftSetting] = [
    .defaultIsolation(MainActor.self),
    .enableUpcomingFeature("NonisolatedNonsendingByDefault"),
    .enableUpcomingFeature("InferIsolatedConformances"),
]

let package = Package(
    name: "Floxxy",
    platforms: [.macOS(.v14)],
    targets: [
        // Everything the app does, so the tests can reach it.
        .target(
            name: "FloxxyKit",
            swiftSettings: mainActor,
            linkerSettings: [.linkedFramework("Carbon")]
        ),
        // The Rust core and its header, made by scripts/build-core.sh.
        .binaryTarget(name: "FloxxyCoreC", path: "build/FloxxyCoreC.xcframework"),
        // The core in the shape the app knows it by.
        .target(
            name: "FloxxyCore", dependencies: ["FloxxyKit", "FloxxyCoreC"],
            swiftSettings: mainActor),
        // The app itself. It only says which core to use.
        .executableTarget(
            name: "Floxxy", dependencies: ["FloxxyKit", "FloxxyCore"], swiftSettings: mainActor),
        // Drives the real app on one of GitHub's Macs. It refuses to run anywhere else.
        .executableTarget(name: "ScreenTest", dependencies: ["Watching"], swiftSettings: mainActor),
        // Measures the real app while its owner uses it. See scripts/measure-live.sh.
        .executableTarget(name: "LiveMeasure", dependencies: ["Watching"], swiftSettings: mainActor),
        // What both of them see of a running app.
        .target(name: "Watching", swiftSettings: mainActor),
        .testTarget(
            name: "FloxxyKitTests", dependencies: ["FloxxyKit", "FloxxyCore", "Watching"],
            swiftSettings: mainActor),
    ]
)
