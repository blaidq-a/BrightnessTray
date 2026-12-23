//! One worker thread per monitor. UI-facing calls never block: they update the cached
//! snapshot optimistically and drop the newest value into a per-monitor mailbox.
//! While a (slow) DDC write is in flight, newer values overwrite older ones, so a
//! slider drag collapses into "write the latest value" instead of a growing queue.

use std::{
    collections::BTreeMap,
    sync::{Arc, Condvar, Mutex},
    thread,
    time::{Duration, Instant},
};

use crate::monitors::{self, Device, MonitorInfo, VCP_BRIGHTNESS, VCP_CONTRAST, VCP_POWER, VCP_VOLUME};

/// Minimum gap between DDC transactions on one monitor (spec recommends >= 50 ms).
const DDC_GAP: Duration = Duration::from_millis(50);

/// A write that fails on a handle older than this means the handle probably went stale
/// (monitor slept or was reconnected). On a newer handle the failure is taken as real,
/// so a monitor that rejects writes cannot cause an endless rescan loop.
const STALE_AFTER: Duration = Duration::from_secs(15);

/// Asks the app to call `Controller::refresh`; must not block.
type Rescan = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct Mailbox {
    values: BTreeMap<u8, u32>, // latest pending value per VCP code
    stop: bool,
    /// The handle is unusable: values are kept here for the next refresh to replay.
    stalled: bool,
}

struct Slot {
    id: String,
    opened: Instant,
    mail: Mutex<Mailbox>,
    cv: Condvar,
}

impl Slot {
    fn new(id: String, stalled: bool, values: BTreeMap<u8, u32>) -> Self {
        Slot {
            id,
            opened: Instant::now(),
            mail: Mutex::new(Mailbox { values, stop: false, stalled }),
            cv: Condvar::new(),
        }
    }
    /// Returns true if the slot is stalled, i.e. only a rescan can deliver the value.
    fn post(&self, code: u8, value: u32) -> bool {
        let mut m = self.mail.lock().unwrap();
        m.values.insert(code, value);
        self.cv.notify_one();
        m.stalled
    }
    /// Keep undelivered values for the next refresh; newer posted values win.
    fn stall(&self, undelivered: impl Iterator<Item = (u8, u32)>) {
        let mut m = self.mail.lock().unwrap();
        for (code, value) in undelivered {
            m.values.entry(code).or_insert(value);
        }
        m.stalled = true;
    }
    /// Values to replay on a new handle. Power is dropped: a late "off" could blank a
    /// monitor in use.
    fn take_undelivered(&self) -> BTreeMap<u8, u32> {
        let mut values = std::mem::take(&mut self.mail.lock().unwrap().values);
        values.remove(&VCP_POWER);
        values
    }
    fn stop(&self) {
        self.mail.lock().unwrap().stop = true;
        self.cv.notify_one();
    }
}

fn run(slot: Arc<Slot>, dev: Device, state: Arc<Mutex<State>>, rescan: Rescan) {
    loop {
        let batch = {
            let mut m = slot.mail.lock().unwrap();
            while (m.values.is_empty() || m.stalled) && !m.stop {
                m = slot.cv.wait(m).unwrap();
            }
            if m.stop {
                return; // `dev` drops here => physical handle destroyed
            }
            std::mem::take(&mut m.values)
        };
        let mut batch = batch.into_iter();
        while let Some((code, value)) = batch.next() {
            if !monitors::write(&dev, code, value) {
                eprintln!("DDC write failed: {} code {code:#04x} = {value}", slot.id);
                if code != VCP_POWER && slot.opened.elapsed() >= STALE_AFTER {
                    slot.stall(std::iter::once((code, value)).chain(batch));
                    rescan();
                    break;
                }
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
    /// Values set while a scan runs (no workers exist then), replayed when it ends.
    held: BTreeMap<String, BTreeMap<u8, u32>>,
}

#[derive(Clone)]
pub struct Controller {
    state: Arc<Mutex<State>>,
    refresh_lock: Arc<Mutex<()>>,
    rescan: Rescan,
}

fn to_raw(pct: u32, max: u32) -> u32 {
    (pct.min(100) * max + 50) / 100
}
fn to_pct(raw: u32, max: u32) -> u32 {
    ((raw.min(max) * 100 + max / 2) / max.max(1)).min(100)
}

impl Controller {
    /// No monitors yet; call `refresh()` (blocking) from a background thread.
    /// `rescan` is called from worker threads when a monitor needs a new handle.
    pub fn new(rescan: impl Fn() + Send + Sync + 'static) -> Self {
        Controller {
            state: Arc::new(Mutex::new(State {
                infos: Vec::new(),
                slots: Vec::new(),
                threads: Vec::new(),
                held: BTreeMap::new(),
            })),
            refresh_lock: Arc::new(Mutex::new(())),
            rescan: Arc::new(rescan),
        }
    }

    pub fn monitors(&self) -> Vec<MonitorInfo> {
        self.state.lock().unwrap().infos.clone()
    }

    /// Re-enumerate (blocking). Concurrent refreshes are serialised.
    /// Values not yet delivered, or set while the (slow) scan runs, are replayed on the
    /// new workers. Returns true if an attached monitor did not answer (scan again later).
    pub fn refresh(&self) -> bool {
        let _guard = self.refresh_lock.lock().unwrap();
        let (known, old_slots, old_threads) = {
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

        let (devices, silent) = monitors::enumerate(&known);

        let mut st = self.state.lock().unwrap();
        let mut pending = std::mem::take(&mut st.held);
        for slot in &old_slots {
            let values = pending.entry(slot.id.clone()).or_default();
            for (code, value) in slot.take_undelivered() {
                values.entry(code).or_insert(value); // held values are newer
            }
        }
        let mut infos = Vec::with_capacity(devices.len());
        for mut dev in devices {
            let values = pending.remove(&dev.info.id).unwrap_or_default();
            apply_pending(&mut dev.info, &values);
            let slot = Arc::new(Slot::new(dev.info.id.clone(), !dev.responsive, values));
            infos.push(dev.info.clone());
            let (s, state, rescan) = (slot.clone(), self.state.clone(), self.rescan.clone());
            st.threads.push(
                thread::Builder::new()
                    .name(format!("ddc-{}", dev.info.name))
                    .spawn(move || run(s, dev, state, rescan))
                    .expect("spawn ddc worker"),
            );
            st.slots.push(slot);
        }
        st.infos = infos;
        silent
    }

    /// Hand a value to the monitor's worker, or hold it while a scan runs.
    fn deliver(&self, st: &mut State, id: &str, code: u8, value: u32) {
        match st.slots.iter().find(|s| s.id == id) {
            Some(slot) => {
                if slot.post(code, value) {
                    (self.rescan)();
                }
            }
            None => {
                st.held.entry(id.to_owned()).or_default().insert(code, value);
            }
        }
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
        self.deliver(&mut st, id, code, value);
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

/// Show values that are still to be written instead of what the hardware reported.
fn apply_pending(info: &mut MonitorInfo, values: &BTreeMap<u8, u32>) {
    if let Some(&v) = values.get(&VCP_BRIGHTNESS) {
        info.brightness = v.min(info.max_brightness);
    }
    if let (Some(&v), Some(contrast)) = (values.get(&VCP_CONTRAST), info.contrast.as_mut()) {
        *contrast = v;
    }
    if let (Some(&v), Some(volume)) = (values.get(&VCP_VOLUME), info.volume.as_mut()) {
        *volume = v;
    }
}

/// Average brightness in percent, for the OSD.
pub fn average_pct(infos: &[MonitorInfo]) -> u32 {
    if infos.is_empty() {
        return 0;
    }
    infos.iter().map(|m| to_pct(m.brightness, m.max_brightness)).sum::<u32>() / infos.len() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monitors::MonitorKind;
    use std::sync::mpsc;

    fn info(id: &str) -> MonitorInfo {
        MonitorInfo {
            id: id.into(),
            name: id.into(),
            brightness: 75,
            max_brightness: 100,
            contrast: Some(50),
            volume: None,
            supports_power: true,
            kind: MonitorKind::Wmi,
        }
    }

    /// A device without a DDC handle rejects every contrast write, like a stale handle does.
    fn start(slot: Slot) -> (Arc<Slot>, mpsc::Receiver<()>, thread::JoinHandle<()>) {
        let (tx, rx) = mpsc::channel();
        let controller = Controller::new(|| {});
        let slot = Arc::new(slot);
        let dev = Device { info: info("a"), handle: None, responsive: true };
        let s = slot.clone();
        let rescan: Rescan = Arc::new(move || { let _ = tx.send(()); });
        let thread = thread::spawn(move || run(s, dev, controller.state, rescan));
        (slot, rx, thread)
    }

    fn slot_with_age(age: Duration) -> Slot {
        let mut slot = Slot::new("a".into(), false, BTreeMap::new());
        slot.opened = Instant::now().checked_sub(age).unwrap();
        slot
    }

    #[test]
    fn failed_write_on_old_handle_keeps_value_and_asks_for_rescan() {
        let (slot, rescans, thread) = start(slot_with_age(STALE_AFTER));
        slot.post(VCP_CONTRAST, 30);
        rescans.recv_timeout(Duration::from_secs(5)).expect("rescan requested");
        slot.stop();
        thread.join().unwrap();
        assert_eq!(slot.mail.lock().unwrap().values.get(&VCP_CONTRAST), Some(&30));
        assert!(slot.mail.lock().unwrap().stalled);
    }

    #[test]
    fn failed_write_on_fresh_handle_gives_up() {
        let (slot, rescans, thread) = start(slot_with_age(Duration::ZERO));
        slot.post(VCP_CONTRAST, 30);
        assert!(rescans.recv_timeout(Duration::from_millis(500)).is_err());
        slot.stop();
        thread.join().unwrap();
        assert!(slot.mail.lock().unwrap().values.is_empty());
    }

    #[test]
    fn failed_power_write_is_never_kept() {
        let (slot, rescans, thread) = start(slot_with_age(STALE_AFTER));
        slot.post(VCP_POWER, 4);
        assert!(rescans.recv_timeout(Duration::from_millis(500)).is_err());
        slot.stop();
        thread.join().unwrap();
        assert!(slot.mail.lock().unwrap().values.is_empty());
    }

    #[test]
    fn power_is_not_replayed_from_a_stalled_slot() {
        let slot = Slot::new("a".into(), true, BTreeMap::new());
        slot.post(VCP_POWER, 4);
        slot.post(VCP_BRIGHTNESS, 40);
        assert_eq!(slot.take_undelivered(), BTreeMap::from([(VCP_BRIGHTNESS, 40)]));
    }

    #[test]
    fn newer_value_wins_over_undelivered_one() {
        let slot = slot_with_age(STALE_AFTER);
        slot.post(VCP_BRIGHTNESS, 60);
        slot.stall([(VCP_BRIGHTNESS, 40), (VCP_CONTRAST, 30)].into_iter());
        let values = &slot.mail.lock().unwrap().values;
        assert_eq!((values[&VCP_BRIGHTNESS], values[&VCP_CONTRAST]), (60, 30));
    }

    #[test]
    fn value_for_stalled_monitor_requests_rescan_and_is_kept() {
        let (tx, rx) = mpsc::channel();
        let controller = Controller::new(move || { let _ = tx.send(()); });
        {
            let mut st = controller.state.lock().unwrap();
            st.infos.push(info("a"));
            st.slots.push(Arc::new(Slot::new("a".into(), true, BTreeMap::new())));
        }
        controller.set_vcp("a", VCP_BRIGHTNESS, 20);
        assert!(rx.try_recv().is_ok());
        let st = controller.state.lock().unwrap();
        assert_eq!(st.slots[0].mail.lock().unwrap().values[&VCP_BRIGHTNESS], 20);
    }

    #[test]
    fn value_set_during_a_scan_is_held_for_replay() {
        let controller = Controller::new(|| {});
        controller.state.lock().unwrap().infos.push(info("a"));
        controller.set_vcp("a", VCP_BRIGHTNESS, 20);
        assert_eq!(controller.state.lock().unwrap().held["a"][&VCP_BRIGHTNESS], 20);
    }

    #[test]
    fn pending_values_replace_hardware_values() {
        let mut m = info("a");
        apply_pending(&mut m, &BTreeMap::from([(VCP_BRIGHTNESS, 150), (VCP_CONTRAST, 10), (VCP_VOLUME, 5)]));
        assert_eq!((m.brightness, m.contrast, m.volume), (100, Some(10), None));
    }

    /// Needs real monitors: `cargo test -- --ignored`. Writes the current brightness back.
    #[test]
    #[ignore]
    fn undelivered_value_survives_refresh_on_real_monitor() {
        let controller = Controller::new(|| {});
        controller.refresh();
        for m in controller.monitors().iter().filter(|m| m.kind == MonitorKind::Ddc) {
            let target = if m.brightness >= 5 { m.brightness - 5 } else { m.brightness + 5 };
            let slot = controller.state.lock().unwrap().slots.iter().find(|s| s.id == m.id).unwrap().clone();
            // As if the old handle had just failed to deliver this value.
            slot.stall(std::iter::once((VCP_BRIGHTNESS, target)));
            controller.refresh();
            thread::sleep(Duration::from_millis(500));
            controller.refresh(); // re-reads the hardware
            let actual = controller.monitors().into_iter().find(|x| x.id == m.id).unwrap().brightness;
            controller.set_vcp(&m.id, VCP_BRIGHTNESS, m.brightness);
            thread::sleep(Duration::from_millis(500));
            assert_eq!(actual, target, "{}", m.name);
        }
    }
}
