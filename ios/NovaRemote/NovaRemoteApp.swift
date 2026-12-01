import SwiftUI
import Network
import CryptoKit
import CoreMotion
import UIKit
import VisionKit
import AVFoundation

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
        let tcp = NWProtocolTCP.Options()
        tcp.noDelay = true
        let c = NWConnection(host: NWEndpoint.Host(address), port: NWEndpoint.Port(rawValue: 47821)!, using: NWParameters(tls: nil, tcp: tcp))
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
                while let end = self.pending.firstIndex(of: 10) {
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
    @State private var scan = false
    @State private var scanError = ""
    @State private var drag = CGSize.zero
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
                        Button { if DataScannerViewController.isSupported { scan = true } else { scanError = "Use manual pairing on this device." } } label: { Label("Scan TV pairing code", systemImage: "qrcode.viewfinder") }.buttonStyle(.bordered)
                        if !scanError.isEmpty { Text(scanError).font(.footnote).foregroundStyle(.secondary) }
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
                        RoundedRectangle(cornerRadius: 22).fill(.white.opacity(0.06)).frame(height: 130)
                            .overlay { VStack(spacing: 8) { Image(systemName: "hand.point.up.left"); Text("Touchpad").font(.caption) }.foregroundStyle(.secondary) }
                            .gesture(DragGesture(minimumDistance: 1).onChanged { value in
                                let dx = Int(max(-100, min(100, (value.translation.width - drag.width) * remote.sensitivity)))
                                let dy = Int(max(-100, min(100, (value.translation.height - drag.height) * remote.sensitivity)))
                                drag = value.translation
                                if dx != 0 || dy != 0 { remote.send("pointer \(dx) \(dy)", haptic: false) }
                            }.onEnded { _ in drag = .zero })
                            .onTapGesture { remote.send("click") }
                        if pointer { Button { remote.send("click") } label: { Label("Pointer click", systemImage: "cursorarrow.click").frame(maxWidth: .infinity).padding() }.buttonStyle(.borderedProminent).tint(.purple) }
                        Button("Disconnect", role: .destructive) { pointer = false; remote.disconnect() }
                    }
                }.padding(24)
            }.background(Color(red: 0.055, green: 0.055, blue: 0.085))
        }.preferredColorScheme(.dark)
        .onChange(of: phase) { _, p in if p == .background { pointer = false; remote.disconnect() } }
        .onChange(of: remote.ready) { _, value in if !value { pointer = false } }
        .sheet(isPresented: $scan) {
            NavigationStack {
                PairingScanner { code in
                    scan = false
                    guard let url = URLComponents(string: code), url.scheme == "novatv", url.host == "pair",
                          let host = url.queryItems?.first(where: { $0.name == "host" })?.value,
                          let key = url.queryItems?.first(where: { $0.name == "key" })?.value else {
                        scanError = "Not a NovaTV pairing code."; return
                    }
                    address = host; secret = key; scanError = ""
                    remote.connect(host: host, secret: key)
                }.navigationTitle("Scan pairing code").navigationBarTitleDisplayMode(.inline)
                    .toolbar { ToolbarItem(placement: .cancellationAction) { Button("Cancel") { scan = false } } }
            }
        }
    }
    func control(_ icon: String, _ label: String, _ command: String) -> some View {
        Button { remote.send(command) } label: {
            Image(systemName: icon).font(.title2.weight(.semibold)).frame(maxWidth: .infinity, minHeight: 62).background(.white.opacity(0.08), in: RoundedRectangle(cornerRadius: 18))
        }.buttonStyle(.plain).accessibilityLabel(label)
    }
}

struct PairingScanner: UIViewControllerRepresentable {
    let onCode: (String) -> Void
    func makeCoordinator() -> Coordinator { Coordinator(onCode: onCode) }
    func makeUIViewController(context: Context) -> DataScannerViewController {
        let scanner = DataScannerViewController(recognizedDataTypes: [.barcode(symbologies: [.qr])], qualityLevel: .balanced, recognizesMultipleItems: false, isHighFrameRateTrackingEnabled: false, isHighlightingEnabled: true)
        scanner.delegate = context.coordinator
        return scanner
    }
    func updateUIViewController(_ scanner: DataScannerViewController, context: Context) {
        if !scanner.isScanning && DataScannerViewController.isAvailable {
            try? scanner.startScanning()
        } else if AVCaptureDevice.authorizationStatus(for: .video) == .notDetermined {
            AVCaptureDevice.requestAccess(for: .video) { granted in
                if granted { DispatchQueue.main.async { try? scanner.startScanning() } }
            }
        }
    }
    static func dismantleUIViewController(_ scanner: DataScannerViewController, coordinator: Coordinator) { scanner.stopScanning() }
    final class Coordinator: NSObject, DataScannerViewControllerDelegate {
        let onCode: (String) -> Void
        private var done = false
        init(onCode: @escaping (String) -> Void) { self.onCode = onCode }
        func dataScanner(_ scanner: DataScannerViewController, didAdd addedItems: [RecognizedItem], allItems: [RecognizedItem]) {
            guard !done else { return }
            for item in addedItems {
                if case .barcode(let barcode) = item, let payload = barcode.payloadStringValue {
                    done = true; scanner.stopScanning(); onCode(payload); return
                }
            }
        }
    }
}
