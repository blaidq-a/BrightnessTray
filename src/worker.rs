//! One worker thread per monitor. UI-facing calls never block: they update the cached
//! snapshot optimistically and drop the newest value into a per-monitor mailbox.
//! While a (slow) DDC write is in flight, newer values overwrite older ones, so a
//! slider drag collapses into "write the latest value" instead of a growing queue.

use std::{
    collections::BTreeMap,
    sync::{Arc, Condvar, Mutex},
    thread,
    time::Duration,
};

use crate::monitors::{self, Device, MonitorInfo, VCP_BRIGHTNESS, VCP_CONTRAST, VCP_POWER, VCP_VOLUME};

/// Minimum gap between DDC transactions on one monitor (spec recommends >= 50 ms).
const DDC_GAP: Duration = Duration::from_millis(50);

#[derive(Default)]
struct Mailbox {
    values: BTreeMap<u8, u32>, // latest pending value per VCP code
    stop: bool,
}

struct Slot {
    id: String,
    mail: Mutex<Mailbox>,
    cv: Condvar,
}

impl Slot {
    fn post(&self, code: u8, value: u32) {
        let mut m = self.mail.lock().unwrap();
        m.values.insert(code, value);
        self.cv.notify_one();
    }
    fn stop(&self) {
        self.mail.lock().unwrap().stop = true;
        self.cv.notify_one();
    }
}

fn run(slot: Arc<Slot>, dev: Device, state: Arc<Mutex<State>>) {
    loop {
        let batch = {
            let mut m = slot.mail.lock().unwrap();
            while m.values.is_empty() && !m.stop {
                m = slot.cv.wait(m).unwrap();
            }
            if m.stop {
                return; // `dev` drops here => physical handle destroyed
            }
            std::mem::take(&mut m.values)
        };
        for (code, value) in batch {
            if !monitors::write(&dev, code, value) {
                eprintln!("DDC write failed: {} code {code:#04x} = {value}", slot.id);
                // Re-sync the cache with the hardware so the next relative step
                // (hotkey / wheel) starts from the real value, not the failed target.
                if let Some(actual) = monitors::read(&dev, code) {
                    let mut st = state.lock().unwrap();
                    if let Some(m) = st.infos.iter_mut().find(|m| m.id == slot.id) {
                        match code {
                            VCP_BRIGHTNESS => m.brightness = actual,
                            VCP_CONTRAST => m.contrast = Some(actual),
                            VCP_VOLUME => m.volume = Some(actual),
                            _ => {}
                        }
                    }
                }
            }
            thread::sleep(DDC_GAP);
        }
    }
}

struct State {
    infos: Vec<MonitorInfo>,
    slots: Vec<Arc<Slot>>,
    threads: Vec<thread::JoinHandle<()>>,
}

#[derive(Clone)]
pub struct Controller {
    state: Arc<Mutex<State>>,
    refresh_lock: Arc<Mutex<()>>,
}

fn to_raw(pct: u32, max: u32) -> u32 {
    (pct.min(100) * max + 50) / 100
}
fn to_pct(raw: u32, max: u32) -> u32 {
    ((raw.min(max) * 100 + max / 2) / max.max(1)).min(100)
}

impl Controller {
    /// No monitors yet; call `refresh()` (blocking) from a background thread.
    pub fn empty() -> Self {
        Controller {
            state: Arc::new(Mutex::new(State { infos: Vec::new(), slots: Vec::new(), threads: Vec::new() })),
            refresh_lock: Arc::new(Mutex::new(())),
        }
    }

    pub fn monitors(&self) -> Vec<MonitorInfo> {
        self.state.lock().unwrap().infos.clone()
    }

    /// Re-enumerate (blocking). Concurrent refreshes are serialised.
    /// Values the user sets while the (slow) scan runs only touch the cache; they are
    /// detected by diffing against the pre-scan snapshot and replayed on the new workers.
    pub fn refresh(&self) -> Vec<MonitorInfo> {
        let _guard = self.refresh_lock.lock().unwrap();
        let (before, old_slots, old_threads) = {
            let mut st = self.state.lock().unwrap();
            (st.infos.clone(), std::mem::take(&mut st.slots), std::mem::take(&mut st.threads))
        };
        // Stop and join old workers so every physical handle is released before re-opening.
        for s in &old_slots {
            s.stop();
        }
        for t in old_threads {
            let _ = t.join();
        }

        let devices = monitors::enumerate();

        let mut st = self.state.lock().unwrap();
        let during = std::mem::take(&mut st.infos); // cache as modified during the scan
        let mut infos = Vec::with_capacity(devices.len());
        for mut dev in devices {
            let slot = Arc::new(Slot { id: dev.info.id.clone(), mail: Mutex::default(), cv: Condvar::new() });
            let (b, d) = (before.iter().find(|m| m.id == dev.info.id), during.iter().find(|m| m.id == dev.info.id));
            if let (Some(b), Some(d)) = (b, d) {
                if d.brightness != b.brightness {
                    dev.info.brightness = d.brightness.min(dev.info.max_brightness);
                    slot.post(VCP_BRIGHTNESS, dev.info.brightness);
                }
                if d.contrast != b.contrast && dev.info.contrast.is_some() {
                    dev.info.contrast = d.contrast;
                    slot.post(VCP_CONTRAST, d.contrast.unwrap_or(0));
                }
                if d.volume != b.volume && dev.info.volume.is_some() {
                    dev.info.volume = d.volume;
                    slot.post(VCP_VOLUME, d.volume.unwrap_or(0));
                }
            }
            infos.push(dev.info.clone());
            let (s, state) = (slot.clone(), self.state.clone());
            st.threads.push(
                thread::Builder::new()
                    .name(format!("ddc-{}", dev.info.name))
                    .spawn(move || run(s, dev, state))
                    .expect("spawn ddc worker"),
            );
            st.slots.push(slot);
        }
        st.infos = infos.clone();
        infos
    }

    /// `value` is raw (0..=max) for the given code.
    pub fn set_vcp(&self, id: &str, code: u8, value: u32) {
        let mut st = self.state.lock().unwrap();
        let Some(i) = st.infos.iter().position(|m| m.id == id) else { return };
        let info = &mut st.infos[i];
        let value = match code {
            VCP_BRIGHTNESS => {
                let v = value.min(info.max_brightness);
                info.brightness = v;
                v
            }
            VCP_CONTRAST => {
                let v = value.min(100);
                info.contrast = Some(v);
                v
            }
            VCP_VOLUME => {
                let v = value.min(100);
                info.volume = Some(v);
                v
            }
            _ => value,
        };
        if let Some(slot) = st.slots.iter().find(|s| s.id == id) {
            slot.post(code, value);
        }
    }

    pub fn set_power(&self, id: &str, on: bool) {
        // 0xD6: 1 = on, 4 = DPM off (wakes on input / DDC).
        let st = self.state.lock().unwrap();
        if let Some(slot) = st.slots.iter().find(|s| s.id == id) {
            slot.post(VCP_POWER, if on { 1 } else { 4 });
        }
    }

    /// `pct` is a percentage 0..=100, scaled to each monitor's own range.
    pub fn set_all_brightness(&self, pct: u32) {
        for (id, max) in self.ids_and_max() {
            self.set_vcp(&id, VCP_BRIGHTNESS, to_raw(pct, max));
        }
    }

    /// Shift every monitor by `delta` percentage points; returns the new snapshot.
    pub fn adjust_all_brightness(&self, delta: i32) -> Vec<MonitorInfo> {
        let targets: Vec<(String, u32)> = self
            .monitors()
            .into_iter()
            .map(|m| {
                let pct = (to_pct(m.brightness, m.max_brightness) as i32 + delta).clamp(0, 100) as u32;
                (m.id, to_raw(pct, m.max_brightness))
            })
            .collect();
        for (id, raw) in targets {
            self.set_vcp(&id, VCP_BRIGHTNESS, raw);
        }
        self.monitors()
    }

    fn ids_and_max(&self) -> Vec<(String, u32)> {
        self.state.lock().unwrap().infos.iter().map(|m| (m.id.clone(), m.max_brightness)).collect()
    }
}

/// Average brightness in percent, for the OSD.
pub fn average_pct(infos: &[MonitorInfo]) -> u32 {
    if infos.is_empty() {
        return 0;
    }
    infos.iter().map(|m| to_pct(m.brightness, m.max_brightness)).sum::<u32>() / infos.len() as u32
}
