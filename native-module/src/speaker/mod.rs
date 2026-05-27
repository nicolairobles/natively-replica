// removed unused anyhow::Result
//
// macOS NOTE: the CoreAudio Tap (core_audio.rs) and ScreenCaptureKit
// (sck.rs) backends depend on the `cidre` crate, whose build script
// invokes xcodebuild. On hosts with only Command Line Tools installed
// that build fails. Until full Xcode is available we route macOS
// through the same fallback stubs used on Linux — system-audio capture
// is then delegated to BlackHole-loopback fed through cpal/microphone
// capture, which is exactly what the local setup uses. The cidre-bound
// source files are intentionally NOT mod-declared here so they never
// reach the compiler.

#[cfg(target_os = "windows")]
pub mod windows;
#[cfg(target_os = "windows")]
pub use windows::list_output_devices;
#[cfg(target_os = "windows")]
pub use windows::SpeakerInput;
#[cfg(target_os = "windows")]
pub use windows::SpeakerStream;
#[cfg(target_os = "windows")]
pub use windows::default_output_device_uid;

#[cfg(not(target_os = "windows"))]
pub mod fallback {
    // Stub implementation for Linux (and any other unsupported platform).
    // The system-audio capture pipeline is macOS/Windows only — `new()` always
    // returns an error, so `stream()` / `pause()` etc. are never reached at
    // runtime. These stubs exist only so the rest of the crate (lib.rs) still
    // type-checks on Linux instead of failing with E0599 on `.stream()` calls.
    // See issue #219.
    use anyhow::Result;
    use ringbuf::HeapCons;
    pub struct SpeakerInput;
    pub struct SpeakerStream;
    impl SpeakerInput {
        pub fn new(_device_id: Option<String>) -> Result<Self> {
            Err(anyhow::anyhow!("Unsupported platform: system audio capture is implemented for macOS and Windows only"))
        }
        pub fn stream(self) -> Result<SpeakerStream> {
            Err(anyhow::anyhow!("Unsupported platform"))
        }
        pub fn sample_rate(&self) -> u32 {
            unreachable!("SpeakerInput::new() always errors on this platform")
        }
        pub fn pause(&mut self) -> Result<()> {
            unreachable!("SpeakerInput::new() always errors on this platform")
        }
        pub fn resume(&mut self) -> Result<()> {
            unreachable!("SpeakerInput::new() always errors on this platform")
        }
    }
    impl SpeakerStream {
        pub fn sample_rate(&self) -> u32 {
            unreachable!("SpeakerStream is never constructed on this platform")
        }
        pub fn take_consumer(&mut self) -> Option<HeapCons<f32>> {
            unreachable!("SpeakerStream is never constructed on this platform")
        }
        pub fn pause(&mut self) {
            unreachable!("SpeakerStream is never constructed on this platform")
        }
        pub fn resume(&mut self) -> Result<()> {
            unreachable!("SpeakerStream is never constructed on this platform")
        }
    }

    pub fn list_output_devices() -> Result<Vec<(String, String)>> {
        // Fallback enumeration via cpal. Mirrors microphone::list_input_devices
        // so the Settings → Audio → Output dropdown is populated even when
        // the cidre-backed Core Audio path is compiled out.
        use cpal::traits::{DeviceTrait, HostTrait};
        let host = cpal::default_host();
        let mut list = Vec::new();
        list.push(("default".to_string(), "Default Output".to_string()));
        if let Ok(devices) = host.output_devices() {
            for device in devices {
                if let Ok(name) = device.name() {
                    list.push((name.clone(), name));
                }
            }
        }
        Ok(list)
    }

    pub fn default_output_device_uid() -> String {
        String::new()
    }
}
#[cfg(not(target_os = "windows"))]
pub use fallback::list_output_devices;
#[cfg(not(target_os = "windows"))]
pub use fallback::SpeakerInput;
#[cfg(not(target_os = "windows"))]
pub use fallback::SpeakerStream;
#[cfg(not(target_os = "windows"))]
pub use fallback::default_output_device_uid;
