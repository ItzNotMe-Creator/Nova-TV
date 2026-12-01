import SwiftUI
import Network
import CryptoKit
import CoreMotion
import UIKit

@main struct NovaRemoteApp: App {
    var body: some Scene { WindowGroup { RemoteView() } }
}

@MainActor final class Remote: ObservableObject {
    @Published var status = "Disconnected"
    @Published var ready = false
    @Published var sensitivity = 1.0
    private var connection: NWConnection?
    private var key: SymmetricKey?
    private var nonce = ""
    private var sequence: UInt64 = 0
    private var pending = Data()
    private var heartbeat: Timer?
    private let motion = CMMotionManager()
    private var generation = UUID()

    func connect(host: String, secret: String) {
        disconnect()
        let bytes = Array(secret.trimmingCharacters(in: .whitespacesAndNewlines).utf8)
        guard bytes.count == 64 else { status = "Enter the 64-character pairing key"; return }
        var decoded = Data()
        for i in stride(from: 0, to: bytes.count, by: 2) {
            guard let value = UInt8(String(decoding: bytes[i...i+1], as: UTF8.self), radix: 16) else { status = "Invalid key"; return }
            decoded.append(value)
        }
        let address = host.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !address.isEmpty else { status = "Enter the TV's local IP address"; return }
        key = SymmetricKey(data: decoded)
        let id = generation
        let c = NWConnection(host: NWEndpoint.Host(address), port: NWEndpoint.Port(rawValue: 47821)!, using: .tcp)
        connection = c
        status = "Connecting…"
        c.stateUpdateHandler = { [weak self] state in
            Task { @MainActor in
                guard let self, self.generation == id else { return }
                switch state {
                case .ready: self.status = "Waiting for challenge"; self.receive(id: id)
                case .failed(let error): self.disconnect(); self.status = error.localizedDescription
                case .cancelled: self.disconnect()
                default: break
                }
            }
        }
        c.start(queue: .global(qos: .userInitiated))
        Task { @MainActor in
            try? await Task.sleep(nanoseconds: 10_000_000_000)
            if generation == id && !ready { disconnect(); status = "Connection timed out" }
        }
    }

    private func receive(id: UUID) {
        connection?.receive(minimumIncompleteLength: 1, maximumLength: 512) { [weak self] data, _, complete, error in
            Task { @MainActor in
                guard let self, self.generation == id else { return }
                if complete || error != nil { self.disconnect(); self.status = "Connection closed"; return }
                if let data { self.pending.append(data) }
                if self.pending.count > 1024 { self.disconnect(); return }
                if let end = self.pending.firstIndex(of: 10) {
                    let line = String(decoding: self.pending[..<end], as: UTF8.self)
                    self.pending.removeSubrange(...end)
                    if self.nonce.isEmpty && line.hasPrefix("NOVA1 ") && line.count == 70 {
                        self.nonce = String(line.dropFirst(6))
                        self.status = "Verifying TV"
                        self.send("ping", haptic: false)
                    } else if line.hasPrefix("ACK "), let key = self.key {
                        let parts = line.split(separator: " ")
                        guard parts.count == 3, let acknowledged = UInt64(parts[1]), acknowledged < self.sequence else {
                            self.disconnect(); self.status = "Invalid TV acknowledgement"; return
                        }
                        let payload = Data("\(self.nonce):\(acknowledged):ack".utf8)
                        let expected = HMAC<SHA256>.authenticationCode(for: payload, using: key).map { String(format: "%02x", $0) }.joined()
                        guard expected == String(parts[2]), self.ready || acknowledged == 0 else {
                            self.disconnect(); self.status = "Pairing key rejected"; return
                        }
                        if !self.ready {
                            self.ready = true; self.status = "Connected · authenticated"
                            self.heartbeat = Timer.scheduledTimer(withTimeInterval: 8, repeats: true) { [weak self] _ in
                                Task { @MainActor in self?.send("ping", haptic: false) }
                            }
                        }
                    } else { self.disconnect(); self.status = "Unexpected server response"; return }
                }
                self.receive(id: id)
            }
        }
    }

    func send(_ command: String, haptic: Bool = true) {
        guard (ready || command == "ping"), !nonce.isEmpty, let key, let connection else { return }
        let id = generation
        let bytes = Data("\(nonce):\(sequence):\(command)".utf8)
        let signature = HMAC<SHA256>.authenticationCode(for: bytes, using: key).map { String(format: "%02x", $0) }.joined()
        sequence += 1
        connection.send(content: Data("\(signature) \(command)\n".utf8), completion: .contentProcessed { [weak self] error in
            if error != nil { Task { @MainActor in if self?.generation == id { self?.disconnect() } } }
        })
        if haptic { UIImpactFeedbackGenerator(style: .light).impactOccurred() }
    }

    func startMotion() {
        guard ready, motion.isGyroAvailable else { return }
        motion.gyroUpdateInterval = 1.0 / 30.0
        motion.startGyroUpdates(to: .main) { [weak self] sample, _ in
            guard let sample else { return }
            let x = sample.rotationRate.y
            let y = sample.rotationRate.x
            Task { @MainActor in
                guard let self else { return }
                let dx = Int(max(-100, min(100, x * 12 * self.sensitivity)))
                let dy = Int(max(-100, min(100, y * 12 * self.sensitivity)))
                if dx != 0 || dy != 0 { self.send("pointer \(dx) \(dy)", haptic: false) }
            }
        }
    }
    func stopMotion() { motion.stopGyroUpdates() }
    func disconnect() {
        generation = UUID()
        heartbeat?.invalidate(); heartbeat = nil
        stopMotion()
        connection?.cancel(); connection = nil
        key = nil; nonce = ""; sequence = 0; pending = Data()
        ready = false; status = "Disconnected"
    }
}

struct RemoteView: View {
    @StateObject private var remote = Remote()
    @State private var address = ""
    @State private var secret = ""
    @State private var pointer = false
    @Environment(\.scenePhase) private var phase

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(spacing: 18) {
                    HStack {
                        Image(systemName: "play.circle.fill").foregroundStyle(.purple)
                        Text("NovaTV").font(.largeTitle.bold())
                        Spacer()
                        Circle().fill(remote.ready ? Color.green : Color.gray).frame(width: 9, height: 9)
                    }
                    Text(remote.status).font(.footnote).foregroundStyle(.secondary)
                    if !remote.ready {
                        TextField("TV IP address", text: $address).keyboardType(.numbersAndPunctuation).textInputAutocapitalization(.never).padding().background(.thinMaterial, in: RoundedRectangle(cornerRadius: 14))
                        SecureField("Pairing key", text: $secret).textInputAutocapitalization(.never).autocorrectionDisabled().padding().background(.thinMaterial, in: RoundedRectangle(cornerRadius: 14))
                        Button("Connect") { remote.connect(host: address, secret: secret) }.buttonStyle(.borderedProminent).tint(.purple)
                    } else {
                        HStack { control("house", "Home", "home"); control("power", "Screen", "screen"); control("arrow.uturn.backward", "Back", "back") }
                        VStack(spacing: 8) {
                            control("chevron.up", "Up", "up")
                            HStack { control("chevron.left", "Left", "left"); control("circle.circle.fill", "OK", "select"); control("chevron.right", "Right", "right") }
                            control("chevron.down", "Down", "down")
                        }.padding().background(.thinMaterial, in: RoundedRectangle(cornerRadius: 30))
                        HStack { control("speaker.minus", "Volume down", "volume_down"); control("speaker.slash", "Mute", "mute"); control("speaker.plus", "Volume up", "volume_up") }
                        Toggle("Magic Pointer", isOn: $pointer).onChange(of: pointer) { _, value in if value { remote.startMotion() } else { remote.stopMotion() } }
                        Slider(value: $remote.sensitivity, in: 0.3...2.5) { Text("Sensitivity") }
                        if pointer { Button { remote.send("click") } label: { Label("Pointer click", systemImage: "cursorarrow.click").frame(maxWidth: .infinity).padding() }.buttonStyle(.borderedProminent).tint(.purple) }
                        Button("Disconnect", role: .destructive) { pointer = false; remote.disconnect() }
                    }
                }.padding(24)
            }.background(Color(red: 0.055, green: 0.055, blue: 0.085))
        }.preferredColorScheme(.dark)
        .onChange(of: phase) { _, p in if p != .active { pointer = false; remote.disconnect() } }
    }
    func control(_ icon: String, _ label: String, _ command: String) -> some View {
        Button { remote.send(command) } label: {
            Image(systemName: icon).font(.title2.weight(.semibold)).frame(maxWidth: .infinity, minHeight: 62).background(.white.opacity(0.08), in: RoundedRectangle(cornerRadius: 18))
        }.buttonStyle(.plain).accessibilityLabel(label)
    }
}
