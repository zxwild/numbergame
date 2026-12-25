use bevy::prelude::info;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream};
use crossbeam_channel::{Receiver, Sender, bounded};
use number_core::AudioConfig;

use crate::engine::{AudioCommand, AudioSynthEngine};

/// Live desktop real-time audio backend powered by `cpal`, falling back silently when headless.
pub struct AudioOutputBackend {
    tx: Sender<AudioCommand>,
    _stream: Option<Stream>,
    pub has_audio_device: bool,
}

unsafe impl Send for AudioOutputBackend {}
unsafe impl Sync for AudioOutputBackend {}

impl AudioOutputBackend {
    pub fn start(volumes: AudioConfig) -> Self {
        let (tx, rx) = bounded::<AudioCommand>(256);

        match try_start_cpal_stream(volumes, rx) {
            Ok(stream) => {
                info!("Procedural audio synthesizer started");
                Self {
                    tx,
                    _stream: Some(stream),
                    has_audio_device: true,
                }
            }
            Err(reason) => {
                info!("Procedural audio running in silent fallback ({reason})");
                Self {
                    tx,
                    _stream: None,
                    has_audio_device: false,
                }
            }
        }
    }

    pub fn headless_silent() -> (Self, Receiver<AudioCommand>) {
        let (tx, rx) = bounded::<AudioCommand>(256);
        (
            Self {
                tx,
                _stream: None,
                has_audio_device: false,
            },
            rx,
        )
    }

    pub fn send(&self, cmd: AudioCommand) {
        let _ = self.tx.try_send(cmd);
    }

    pub fn pump(&self) {}
}

fn try_start_cpal_stream(
    volumes: AudioConfig,
    rx: Receiver<AudioCommand>,
) -> Result<Stream, String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| "no default audio output device".to_string())?;
    let supported = device
        .default_output_config()
        .map_err(|e| format!("default output config unavailable: {e}"))?;

    let sample_format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let sample_rate = config.sample_rate as f32;
    let channels = config.channels as usize;

    let engine = AudioSynthEngine::new(sample_rate, volumes);

    let stream = match sample_format {
        SampleFormat::F32 => build_typed_stream::<f32>(&device, &config, channels, engine, rx)?,
        SampleFormat::I16 => build_typed_stream::<i16>(&device, &config, channels, engine, rx)?,
        SampleFormat::U16 => build_typed_stream::<u16>(&device, &config, channels, engine, rx)?,
        other => return Err(format!("unsupported sample format: {other:?}")),
    };

    stream
        .play()
        .map_err(|e| format!("failed to start audio stream: {e}"))?;
    Ok(stream)
}

fn build_typed_stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    channels: usize,
    mut engine: AudioSynthEngine,
    rx: Receiver<AudioCommand>,
) -> Result<Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let ch = channels.max(1);
    let mut scratch = Vec::<f32>::new();
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _| {
                while let Ok(cmd) = rx.try_recv() {
                    engine.apply_command(cmd);
                }
                if scratch.len() != data.len() {
                    scratch.resize(data.len(), 0.0);
                }
                engine.render_interleaved_f32(&mut scratch, ch);
                for (dst, &src) in data.iter_mut().zip(scratch.iter()) {
                    *dst = T::from_sample(src);
                }
            },
            |err| {
                bevy::prelude::warn!("cpal output stream error: {err}");
            },
            None,
        )
        .map_err(|e| format!("failed to build output stream: {e}"))
}
