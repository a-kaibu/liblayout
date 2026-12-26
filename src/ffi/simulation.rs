//! Deterministic simulation and real threads exercising the same C ABI model.
use super::*;
use proptest::{
    prelude::RngExt,
    test_runner::{RngAlgorithm, TestRng},
};
use serde_json::Value;
use std::{collections::BTreeMap, ffi::CStr};

const SCENE: &str = "<main style='display:flex;align-items:start'>\
    <video input='a' style='height:100px;aspect-ratio:auto'/>\
    <video input='b' style='flex:1;height:100px'/></main>";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    Open,
    Compile(u32),
    MissingInput,
    BadSar,
    ZeroWidth,
    Read,
    Close,
}

fn schedule(seed: u64) -> BTreeMap<(u32, usize), (usize, Event)> {
    let mut key = [0; 32];
    key[..8].copy_from_slice(&seed.to_le_bytes());
    let mut rng = TestRng::from_seed(RngAlgorithm::ChaCha, &key);
    let mut events = BTreeMap::new();
    for client in 0..3 {
        let mut tick = 0;
        for _ in 0..3 {
            let width = rng.random_range(100..=640);
            let mut faults = [Event::MissingInput, Event::BadSar];
            if rng.random_bool(0.5) {
                faults.swap(0, 1);
            }
            let mut actions = vec![
                Event::Open,
                Event::Read,
                Event::Compile(width),
                faults[0],
                Event::ZeroWidth,
                Event::Read,
                Event::Compile(width + 1),
            ];
            // Vary both the per-client history and cross-client interleavings.
            // Only operations on a live handle are generated.
            if !cfg!(miri) {
                for _ in 0..rng.random_range(1..=12) {
                    actions.push(match rng.random_range(0..6) {
                        0 => Event::MissingInput,
                        1 => Event::BadSar,
                        2 => Event::ZeroWidth,
                        3 => Event::Read,
                        _ => Event::Compile(rng.random_range(1..=959)),
                    });
                }
            }
            actions.extend([faults[1], Event::Compile(width), Event::Close]);
            for action in actions {
                // Global insertion order breaks ties without consulting wall time.
                tick += rng.random_range(0..=7);
                events.insert((tick, events.len()), (client, action));
            }
        }
    }
    events
}

#[derive(Default)]
struct Client {
    handle: *mut LLDocument,
    // Independent model: a 100px high frame with SAR 1:1 has width equal to
    // the source width when the source is also 100px high.
    expected_width: Option<u32>,
}

impl Drop for Client {
    fn drop(&mut self) {
        // SAFETY: a live handle is owned exclusively. Close takes it out first.
        unsafe { ll_destroy(self.handle) }
    }
}

impl Client {
    fn apply(&mut self, event: Event, context: &str) {
        // SAFETY: handles belong to this client, all buffers are live and local,
        // and no scene pointer survives a call to compile or destroy.
        unsafe {
            match event {
                Event::Open => {
                    assert!(self.handle.is_null(), "{context}");
                    self.handle = ll_parse(
                        crate::abi::VERSION,
                        SCENE.as_ptr().cast(),
                        SCENE.len(),
                        960,
                        540,
                        25,
                        1,
                        ptr::null_mut(),
                        0,
                    );
                    assert!(!self.handle.is_null(), "{context}");
                }
                Event::Close => {
                    assert!(!self.handle.is_null(), "{context}");
                    ll_destroy(std::mem::take(&mut self.handle));
                    self.expected_width = None;
                }
                Event::Read => {}
                Event::Compile(_) | Event::MissingInput | Event::BadSar | Event::ZeroWidth => {
                    let width = if let Event::Compile(w) = event {
                        Some(w)
                    } else {
                        None
                    };
                    let sources = [Source {
                        width: if event == Event::ZeroWidth {
                            0
                        } else {
                            width.unwrap_or(480)
                        },
                        height: 100,
                        sar_num: 1,
                        sar_den: u32::from(event != Event::BadSar),
                    }; 2];
                    let count = if event == Event::MissingInput { 1 } else { 2 };
                    let rc = ll_compile(self.handle, sources.as_ptr(), count, ptr::null_mut(), 0);
                    assert_eq!(rc, if width.is_some() { 0 } else { -1 }, "{context}");
                    self.expected_width = width;
                }
            }
        }
    }

    fn check(&self, context: &str) {
        // SAFETY: getters accept NULL. The JSON is borrowed only for this check.
        unsafe {
            assert_eq!(
                ll_video_count(self.handle),
                if self.handle.is_null() { 0 } else { 2 },
                "{context}"
            );
            assert_eq!(ll_text_count(self.handle), 0, "{context}");
            let json = ll_scene(self.handle);
            assert_eq!(json.is_null(), self.expected_width.is_none(), "{context}");
            if let Some(width) = self.expected_width {
                let scene: Value = serde_json::from_slice(CStr::from_ptr(json).to_bytes())
                    .unwrap_or_else(|e| panic!("{context}: {e}"));
                let inputs = &scene["inputs"];
                assert_eq!(
                    inputs[0]["dst_rect"]["x1"],
                    format!("{width}/960"),
                    "{context}"
                );
                assert_eq!(
                    inputs[0]["dst_rect"]["x1"], inputs[1]["dst_rect"]["x0"],
                    "{context}"
                );
            }
        }
    }
}

#[test]
fn interleaved_clients() {
    let seeds: Vec<u64> = match std::env::var("LAYOUT_DST_SEED") {
        Ok(s) => vec![s.parse().expect("LAYOUT_DST_SEED must be a u64")],
        Err(_) if cfg!(miri) => vec![0],
        Err(_) => (0..32).collect(),
    };
    for seed in seeds {
        let mut clients: [Client; 3] = Default::default();
        for ((tick, sequence), (id, event)) in schedule(seed) {
            let context = format!(
                "LAYOUT_DST_SEED={seed} tick={tick} seq={sequence} client={id} event={event:?}"
            );
            clients[id].apply(event, &context);
            for (i, client) in clients.iter().enumerate() {
                client.check(&format!("{context} observed={i}"));
            }
        }
        assert!(clients.iter().all(|c| c.handle.is_null()));
    }
}

#[test]
fn concurrent_clients() {
    // Handles must never cross threads. Only the start barrier is shared.
    let (workers, rounds) = if cfg!(miri) { (2, 1) } else { (4, 16) };
    let start = std::sync::Barrier::new(workers);
    std::thread::scope(|scope| {
        for id in 0..workers {
            let start = &start;
            scope.spawn(move || {
                let mut client = Client::default();
                start.wait();
                for round in 0..rounds {
                    let width = 120 + (id * 100 + round) as u32;
                    for event in [
                        Event::Open,
                        Event::Compile(width),
                        Event::BadSar,
                        Event::Compile(width + 1),
                        Event::MissingInput,
                        Event::Close,
                    ] {
                        let context = format!("worker={id} round={round} event={event:?}");
                        client.apply(event, &context);
                        std::thread::yield_now();
                        client.check(&context);
                    }
                }
            });
        }
    });
}
