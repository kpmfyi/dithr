import Foundation
import ScreenCaptureKit
import CoreMedia
import AVFoundation

/// Lightweight macOS ScreenCaptureKit audio-only loopback helper for Dithr.
/// Captures desktop system audio (excluding Dithr itself) at 48 kHz mono Float32 PCM
/// and writes raw little-endian Float32 samples continuously to stdout.
@available(macOS 13.0, *)
final class AudioTapOutput: NSObject, SCStreamOutput, SCStreamDelegate {
    private let stdoutHandle = FileHandle.standardOutput

    func stream(_ stream: SCStream, didOutputSampleBuffer sampleBuffer: CMSampleBuffer, of type: SCStreamOutputType) {
        guard type == .audio else { return }
        guard CMSampleBufferIsValid(sampleBuffer), CMSampleBufferDataIsReady(sampleBuffer) else { return }

        var blockBuffer: CMBlockBuffer?
        var audioBufferList = AudioBufferList(
            mNumberBuffers: 1,
            mBuffers: AudioBuffer(mNumberChannels: 1, mDataByteSize: 0, mData: nil)
        )
        let status = CMSampleBufferGetAudioBufferListWithRetainedBlockBuffer(
            sampleBuffer,
            bufferListSizeNeededOut: nil,
            bufferListOut: &audioBufferList,
            bufferListSize: MemoryLayout<AudioBufferList>.size,
            blockBufferAllocator: nil,
            blockBufferMemoryAllocator: nil,
            flags: kCMSampleBufferFlag_AudioBufferList_Assure16ByteAlignment,
            blockBufferOut: &blockBuffer
        )
        guard status == noErr, let dataPtr = audioBufferList.mBuffers.mData else { return }
        let byteCount = Int(audioBufferList.mBuffers.mDataByteSize)
        if byteCount > 0 {
            let data = Data(bytesNoCopy: dataPtr, count: byteCount, deallocator: .none)
            do {
                try stdoutHandle.write(contentsOf: data)
            } catch {
                exit(0)
            }
        }
    }

    func stream(_ stream: SCStream, didStopWithError error: Error) {
        fputs("dithr-audiotap stopped: \(error.localizedDescription)\n", stderr)
        exit(1)
    }
}

@available(macOS 13.0, *)
func runTap() async -> Never {
    do {
        let content = try await SCShareableContent.excludingDesktopWindows(false, onScreenWindowsOnly: false)
        guard let display = content.displays.first else {
            fputs("dithr-audiotap: no display available for ScreenCaptureKit\n", stderr)
            exit(2)
        }
        let filter = SCContentFilter(display: display, excludingApplications: [], exceptingWindows: [])
        let config = SCStreamConfiguration()
        config.capturesAudio = true
        config.excludesCurrentProcessAudio = true
        config.sampleRate = 48000
        config.channelCount = 1
        // Minimal video footprint since we only consume .audio sample buffers
        config.width = 2
        config.height = 2
        config.showsCursor = false
        config.queueDepth = 3
        config.minimumFrameInterval = CMTime(value: 10, timescale: 1)

        let output = AudioTapOutput()
        let stream = SCStream(filter: filter, configuration: config, delegate: output)
        let queue = DispatchQueue(label: "dithr.audiotap.queue", qos: .userInteractive)
        try stream.addStreamOutput(output, type: .audio, sampleHandlerQueue: queue)
        try await stream.startCapture()
        fputs("dithr-audiotap: streaming 48000Hz mono f32\n", stderr)

        // Park forever until killed by parent process
        while true {
            try await Task.sleep(nanoseconds: 60_000_000_000)
        }
    } catch {
        fputs("dithr-audiotap error: \(error.localizedDescription)\n", stderr)
        exit(3)
    }
}

if #available(macOS 13.0, *) {
    Task {
        await runTap()
    }
    RunLoop.main.run()
} else {
    fputs("dithr-audiotap requires macOS 13.0+\n", stderr)
    exit(4)
}
