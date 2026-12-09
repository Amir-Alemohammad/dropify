//! Dev tool: decodes audio files fully through the app's `TrackDecoder`, with no audio output.
//!
//! Usage: `cargo run --example decode_check -- <file-or-folder>...`
//! Files are only read. Exits non-zero when any file fails.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use dropify_lib::errors::AppError;
use dropify_lib::player::TrackDecoder;
use rodio::Source;

const AUDIO_EXTENSIONS: [&str; 7] = ["mp3", "m4a", "flac", "ogg", "wav", "opus", "aac"];

/// Collects the audio files named by the command line, expanding folders one level deep.
struct FileCollector;

impl FileCollector {
    fn collect(inputs: &[PathBuf]) -> Vec<PathBuf> {
        let mut files = Vec::new();
        for input in inputs {
            if input.is_dir() {
                Self::collect_dir(input, &mut files);
            } else {
                files.push(input.clone());
            }
        }
        files.sort();
        files
    }

    fn collect_dir(dir: &Path, files: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            eprintln!("cannot read folder {}", dir.display());
            return;
        };
        for path in entries.flatten().map(|entry| entry.path()) {
            if path.is_dir() {
                Self::collect_dir(&path, files);
            } else if Self::is_audio(&path) {
                files.push(path);
            }
        }
    }

    fn is_audio(path: &Path) -> bool {
        path.extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| AUDIO_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
    }
}

/// What a full decode of one file found.
struct Decoded {
    millis: u64,
    sample_rate: u32,
    channels: u16,
    failure: Option<AppError>,
}

/// Decodes one file end to end and prints a line about it.
struct FileCheck<'a> {
    path: &'a Path,
}

impl FileCheck<'_> {
    /// Returns true when the file decoded cleanly.
    fn run(&self) -> bool {
        let probed = TrackDecoder::probe(self.path);
        let decoded = self.decode_all();
        let ok = probed.is_ok() && decoded.as_ref().is_ok_and(|d| d.failure.is_none());
        println!(
            "{:<60} fmt={:<5} probed={:>8} decoded={:>8} rate={:>6} ch={} {}",
            self.name(),
            self.format(),
            probed
                .as_ref()
                .map_or("-".to_string(), |info| format!("{}ms", info.duration_ms)),
            decoded
                .as_ref()
                .map_or("-".to_string(), |d| format!("{}ms", d.millis)),
            decoded.as_ref().map_or(0, |d| d.sample_rate),
            decoded.as_ref().map_or(0, |d| d.channels),
            Self::verdict(&probed.err(), &decoded),
        );
        ok
    }

    fn decode_all(&self) -> Result<Decoded, AppError> {
        let decoder = TrackDecoder::open(self.path)?;
        let failure_slot = decoder.failure_slot();
        let (sample_rate, channels) = (decoder.sample_rate().get(), decoder.channels().get());
        let samples = decoder.count() as u64;
        let frames = samples / u64::from(channels);
        Ok(Decoded {
            millis: frames * 1000 / u64::from(sample_rate),
            sample_rate,
            channels,
            failure: failure_slot.take(),
        })
    }

    fn verdict(probe_error: &Option<AppError>, decoded: &Result<Decoded, AppError>) -> String {
        let error = match (probe_error, decoded) {
            (_, Err(error)) => Some(error),
            (
                _,
                Ok(Decoded {
                    failure: Some(error),
                    ..
                }),
            ) => Some(error),
            (Some(error), _) => Some(error),
            _ => None,
        };
        error.map_or("OK".to_string(), |error| error.code().to_string())
    }

    fn name(&self) -> String {
        self.path
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
    }

    fn format(&self) -> String {
        self.path
            .extension()
            .map_or_else(String::new, |ext| ext.to_string_lossy().to_lowercase())
    }
}

fn main() -> ExitCode {
    let inputs: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let files = FileCollector::collect(&inputs);
    let failed = files
        .iter()
        .filter(|path| !FileCheck { path }.run())
        .count();
    println!("{} files, {} failed", files.len(), failed);
    if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
