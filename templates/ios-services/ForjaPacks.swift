import AppleArchive
import CryptoKit
import Foundation
import System

// File packs that arrive after the install (fast_follow and on_demand), downloaded from the address in ios.packs_url of forja.json.
// Forja copies this file into the game's Swift package only when the game has that address and one of these packs
// (crates/forja_cli/src/iphone.rs); without it, ForjaNative answers that everything is already in the app. Only Apple's own libraries.
//
// ForjaPacks.json, in the app, says the file of each pack and its SHA-256 (crates/forja_cli/src/iphone_packs.rs): what the server sends
// is only opened when it is exactly what the build made. The name of the file changes with its content, so a new version of the app
// downloads again only the packs that changed.
final class Packs {
    static let shared = Packs()

    nonisolated struct Pack: Decodable, Sendable { let file: String, sha256: String, bytes: Int64, follow: Bool }
    nonisolated private struct Index: Decodable { let url: URL, packs: [String: Pack] }

    private let index: Index?
    /// Not in Caches, which the phone empties by itself; and out of the backup, as it can be downloaded again.
    private let home: URL
    /// The download of each pack that counts now. Its number tells it from one that was dropped or replaced.
    private var going: [String: (id: UUID, task: URLSessionDownloadTask)] = [:]

    private init() {
        index = (try? Data(contentsOf: Bundle.main.bundleURL.appendingPathComponent("ForjaPacks.json"))).flatMap { try? JSONDecoder().decode(Index.self, from: $0) }
        var home = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0].appendingPathComponent("forja-packs")
        try? FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
        var out = URLResourceValues()
        out.isExcludedFromBackup = true
        try? home.setResourceValues(out)
        self.home = home
        // Packs of an earlier version of the app, and what a closed app left half done.
        let ours = Set(index?.packs.values.map { folder($0).lastPathComponent } ?? [])
        for old in (try? FileManager.default.contentsOfDirectory(at: home, includingPropertiesForKeys: nil)) ?? [] where !ours.contains(old.lastPathComponent) {
            try? FileManager.default.removeItem(at: old)
        }
    }
    private func folder(_ p: Pack) -> URL { home.appendingPathComponent((p.file as NSString).deletingPathExtension) }
    /// The folder only gets this name when everything is inside.
    private func isHere(_ p: Pack) -> Bool { FileManager.default.fileExists(atPath: folder(p).path) }

    func call(_ ask: Ask) {
        switch ask.name {
        case "pack.states":
            for name in ask.data["names"] as? [String] ?? [] { look(name) }
        case "pack.fetch": fetch(ask.text("name"), again: 2)
        case "pack.remove":
            let name = ask.text("name")
            going.removeValue(forKey: name)?.task.cancel()
            if let p = index?.packs[name] { try? FileManager.default.removeItem(at: folder(p)) }
            tell(name, "not_installed")
        default: return ask.fail("packs: unknown request \(ask.name)")
        }
        ask.ok()
    }

    private func look(_ name: String) {
        // A pack that is not in the list went inside the app.
        guard let p = index?.packs[name] else { return tell(name, "ready") }
        if isHere(p) { return tell(name, "ready", p.bytes, p.bytes, path: folder(p).path) }
        tell(name, "not_installed", 0, p.bytes)
        if p.follow { fetch(name, again: 2, quiet: true) }
    }

    /// `quiet`: nobody asked for it (fast_follow). It waits for Wi-Fi, and when it doesn't arrive the game can still ask with pack_load.
    private func fetch(_ name: String, again: Int, quiet: Bool = false) {
        guard let index, let p = index.packs[name] else { return tell(name, "ready") }
        if isHere(p) { return tell(name, "ready", p.bytes, p.bytes, path: folder(p).path) }
        // Someone is waiting now: the quiet one gives its place to one that also uses mobile data.
        going.removeValue(forKey: name)?.task.cancel()
        var request = URLRequest(url: index.url.appendingPathComponent(p.file), cachePolicy: .reloadIgnoringLocalCacheData, timeoutInterval: 30)
        request.allowsExpensiveNetworkAccess = !quiet
        request.allowsConstrainedNetworkAccess = !quiet
        let id = UUID(), part = home.appendingPathComponent("\(id.uuidString).part"), to = folder(p)
        // The downloaded file goes away when this block ends: it is checked and opened here, away from the thread that draws the game.
        let task = URLSession.shared.downloadTask(with: request) { @Sendable file, answer, error in
            var end = End.done
            if let error { end = End(error) } else if let code = (answer as? HTTPURLResponse)?.statusCode, code != 200 { end = .refused(code) } else if let file { end = open(file, p, part, to) }
            try? FileManager.default.removeItem(at: part)
            Task { @MainActor in Packs.shared.ended(name, id, end, again, quiet) }
        }
        going[name] = (id, task)
        tell(name, "pending", 0, p.bytes)
        task.resume()
        Task {
            var last: Int64 = 0
            while going[name]?.id == id {
                let done = min(task.countOfBytesReceived, p.bytes)
                if done > last { last = done; tell(name, "downloading", done, p.bytes) }
                try? await Task.sleep(nanoseconds: 100_000_000)
            }
        }
    }

    private func ended(_ name: String, _ id: UUID, _ end: End, _ again: Int, _ quiet: Bool) {
        guard let p = index?.packs[name], going[name]?.id == id else { return }
        going[name] = nil
        if end == .done { return tell(name, "ready", p.bytes, p.bytes, path: folder(p).path) }
        // The connection fell in the middle, like when the phone changes from Wi-Fi to mobile data.
        if end == .cut && again > 0 { return fetch(name, again: again - 1, quiet: quiet) }
        if quiet { tell(name, "not_installed", 0, p.bytes) } else { tell(name, "failed", 0, p.bytes, error: end.words) }
    }

    private func tell(_ name: String, _ state: String, _ done: Int64 = 0, _ total: Int64 = 0, path: String = "", error: String = "") {
        engine?.pack(name, state, done, total, path, error)
    }
}

/// How a download ended.
nonisolated private enum End: Equatable, Sendable {
    case done, cut, offline, full, changed
    case refused(Int), other(String)

    init(_ error: Error) {
        let e = error as NSError
        let under = e.userInfo[NSUnderlyingErrorKey] as? NSError
        if [e, under].contains(where: { $0?.domain == NSPOSIXErrorDomain && $0?.code == Int(ENOSPC) }) { self = .full; return }
        switch (error as? URLError)?.code {
        case .networkConnectionLost, .timedOut: self = .cut
        case .notConnectedToInternet, .dataNotAllowed, .internationalRoamingOff, .cannotFindHost, .cannotConnectToHost, .dnsLookupFailed: self = .offline
        case .cannotWriteToFile, .cannotCreateFile, .cannotMoveFile: self = .full
        default: self = .other(error.localizedDescription)
        }
    }
    /// Stable code, then the reason in plain words: the same ones of the Android app (ForjaPacks.java).
    var words: String {
        switch self {
        case .done: ""
        case .cut, .offline: "no_internet: No internet connection. Try again when the device is online."
        case .full: "no_space: Not enough space on the device. Free up some space and try again."
        case .changed: "broken_download: The file that arrived is not the one of this version of the app. Check that the packs of this build are at ios.packs_url."
        case .refused(404), .refused(403): "pack_not_found: The server does not have this pack. Check that the packs of this build are at ios.packs_url."
        case .refused(let code): "server_error: The server answered \(code). Try again later."
        case .other(let why): "server_error: \(why)"
        }
    }
}

/// Checks the downloaded file and puts what is inside it in `to`, passing through `part`.
nonisolated private func open(_ file: URL, _ p: Packs.Pack, _ part: URL, _ to: URL) -> End {
    guard let hash = try? sha256(file), hash == p.sha256 else { return .changed }
    do {
        try FileManager.default.createDirectory(at: part, withIntermediateDirectories: true)
        try extract(file, part)
        if FileManager.default.fileExists(atPath: to.path) { return .done }
        try FileManager.default.moveItem(at: part, to: to)
        return .done
    } catch {
        // The file is right (its hash was checked): what is missing is room for what is inside it.
        return .full
    }
}
nonisolated private func sha256(_ file: URL) throws -> String {
    let f = try FileHandle(forReadingFrom: file)
    defer { try? f.close() }
    var h = SHA256()
    while let part = try f.read(upToCount: 1 << 20), !part.isEmpty { h.update(data: part) }
    return h.finalize().map { String(format: "%02x", $0) }.joined()
}
nonisolated private func extract(_ file: URL, _ to: URL) throws {
    struct NotOpened: Error {}
    guard let from = ArchiveByteStream.fileStream(path: FilePath(file.path), mode: .readOnly, options: [], permissions: []) else { throw NotOpened() }
    defer { try? from.close() }
    guard let plain = ArchiveByteStream.decompressionStream(readingFrom: from) else { throw NotOpened() }
    defer { try? plain.close() }
    guard let entries = ArchiveStream.decodeStream(readingFrom: plain) else { throw NotOpened() }
    defer { try? entries.close() }
    guard let out = ArchiveStream.extractStream(extractingTo: FilePath(to.path), flags: [.ignoreOperationNotPermitted]) else { throw NotOpened() }
    do { _ = try ArchiveStream.process(readingFrom: entries, writingTo: out) } catch { try? out.close(); throw error }
    // What is still to be written goes now: an error here is also a pack that is not whole.
    try out.close()
}
