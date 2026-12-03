pub mod capture;
pub mod codec;
pub mod packetizer;

pub use capture::{
    compute_auto_bitrate_bps, enumerate_capture_targets, request_screen_capture_permission,
    CaptureTarget, RawRgbaFrame, ScreenCapturer, StreamBitrateMode, StreamConfig, StreamFps,
    StreamResolution, SyntheticPatternCapture, VideoCodec, BITRATE_AUTO, MAX_MANUAL_BITRATE_BPS,
    MIN_MANUAL_BITRATE_BPS, STREAM_BITRATE_PRESETS_BPS,
};
pub use codec::{
    detect_hardware_encoder_backend, is_hevc_hardware_supported, DecoderError, EncodedVideoFrame,
    H264Decoder, H264Encoder,
};
pub use packetizer::{fragment_frame, FrameReassembler, ReassembledFrame, VideoPacketOut};
