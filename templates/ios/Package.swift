// swift-tools-version: 6.3
// The phone side of the game on the iPhone. Forja fills in this file for each game and compiles it with xcodebuild
// (crates/forja_cli/src/iphone.rs): only what the game's forja.json turned on comes in.
import PackageDescription

let package = Package(
    name: "ForjaNative",
    platforms: [.iOS("__MIN_IOS__")],
    products: [.library(name: "ForjaNative", type: .dynamic, targets: ["ForjaNative"])],
    dependencies: [
        __PACKAGES__
    ],
    targets: [
        .target(
            name: "ForjaNative",
            dependencies: [
                __PRODUCTS__
            ],
            swiftSettings: [
                .defaultIsolation(MainActor.self),
                __DEFINES__
            ],
            // Google's and Firebase's libraries need it: without it, part of their code stays out.
            linkerSettings: [.unsafeFlags(["-Xlinker", "-ObjC"])]
        )
    ]
)
