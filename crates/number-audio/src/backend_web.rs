use std::cell::RefCell;
use std::rc::Rc;

use bevy::prelude::{info, warn};
use crossbeam_channel::{Receiver, Sender, bounded};
use js_sys::{Array, Float32Array, Reflect};
use number_core::AudioConfig;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;
use web_sys::{MessageEvent, MessagePort};

use crate::engine::{AudioCommand, AudioSynthEngine};

const DEFAULT_CHUNK_FRAMES: usize = 2048;
const INITIAL_PREFILL_FRAMES: usize = 4096;

/// WebAssembly audio backend streaming synthesized stereo PCM to an `AudioWorklet` over `MessagePort`.
pub struct AudioOutputBackend {
    tx: Sender<AudioCommand>,
    state: Option<Rc<RefCell<WebAudioState>>>,
    _on_message: Option<Closure<dyn FnMut(MessageEvent)>>,
    pub has_audio_device: bool,
}

struct WebAudioState {
    port: MessagePort,
    engine: AudioSynthEngine,
    rx: Receiver<AudioCommand>,
    scratch: Vec<f32>,
}

impl WebAudioState {
    fn drain_commands(&mut self) {
        while let Ok(cmd) = self.rx.try_recv() {
            self.engine.apply_command(cmd);
        }
    }

    fn render_and_post(&mut self, frames: usize) {
        if is_document_hidden() {
            self.drain_commands();
            return;
        }
        self.drain_commands();
        let frames = frames.clamp(256, 8192);
        let sample_count = frames * 2;
        if self.scratch.len() != sample_count {
            self.scratch.resize(sample_count, 0.0);
        }
        self.engine.render_interleaved_f32(&mut self.scratch, 2);

        let typed = Float32Array::from(self.scratch.as_slice());
        let transfer = Array::of1(&typed.buffer());
        if let Err(err) = self.port.post_message_with_transferable(&typed, &transfer) {
            warn!("Web AudioWorklet postMessage failed: {err:?}");
        }
    }
}

unsafe impl Send for AudioOutputBackend {}
unsafe impl Sync for AudioOutputBackend {}

impl AudioOutputBackend {
    pub fn start(volumes: AudioConfig) -> Self {
        let (tx, rx) = bounded::<AudioCommand>(256);

        match try_attach_web_worklet(volumes, rx) {
            Ok((state, on_message)) => {
                info!("Web AudioWorklet procedural synthesizer attached");
                Self {
                    tx,
                    state: Some(state),
                    _on_message: Some(on_message),
                    has_audio_device: true,
                }
            }
            Err(reason) => {
                info!("Web procedural audio running in silent fallback ({reason})");
                Self {
                    tx,
                    state: None,
                    _on_message: None,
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
                state: None,
                _on_message: None,
                has_audio_device: false,
            },
            rx,
        )
    }

    pub fn send(&self, cmd: AudioCommand) {
        let _ = self.tx.try_send(cmd);
    }

    pub fn pump(&self) {
        if let Some(ref state) = self.state
            && let Ok(mut guard) = state.try_borrow_mut()
        {
            guard.drain_commands();
        }
    }
}

type WebWorkletHandle = (Rc<RefCell<WebAudioState>>, Closure<dyn FnMut(MessageEvent)>);

fn try_attach_web_worklet(
    volumes: AudioConfig,
    rx: Receiver<AudioCommand>,
) -> Result<WebWorkletHandle, String> {
    let window = web_sys::window().ok_or_else(|| "browser window unavailable".to_string())?;
    let bridge = Reflect::get(&window, &JsValue::from_str("__numbergameAudio"))
        .map_err(|_| "failed to read window.__numbergameAudio".to_string())?;
    if bridge.is_undefined() || bridge.is_null() {
        return Err("window.__numbergameAudio not initialized".to_string());
    }

    let port_val = Reflect::get(&bridge, &JsValue::from_str("port"))
        .map_err(|_| "missing AudioWorklet MessagePort".to_string())?;
    let port: MessagePort = port_val
        .dyn_into()
        .map_err(|_| "__numbergameAudio.port is not a MessagePort".to_string())?;

    let sample_rate = Reflect::get(&bridge, &JsValue::from_str("sampleRate"))
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(48_000.0) as f32;

    let engine = AudioSynthEngine::new(sample_rate, volumes);
    let state = Rc::new(RefCell::new(WebAudioState {
        port: port.clone(),
        engine,
        rx,
        scratch: Vec::with_capacity(INITIAL_PREFILL_FRAMES * 2),
    }));

    let state_cb = Rc::clone(&state);
    let on_message = Closure::wrap(Box::new(move |ev: MessageEvent| {
        let frames = ev
            .data()
            .as_f64()
            .map(|n| n.round() as usize)
            .unwrap_or(DEFAULT_CHUNK_FRAMES);
        if let Ok(mut guard) = state_cb.try_borrow_mut() {
            guard.render_and_post(frames);
        }
    }) as Box<dyn FnMut(MessageEvent)>);

    port.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    port.start();

    state.borrow_mut().render_and_post(INITIAL_PREFILL_FRAMES);
    Ok((state, on_message))
}

fn is_document_hidden() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .map(|d| d.hidden())
        .unwrap_or(false)
}
