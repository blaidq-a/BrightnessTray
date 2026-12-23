//! DDC/CI (dxva2) + WMI (internal panel) monitor access.
//! Every call here may block for tens of milliseconds; only call from worker threads.

use std::{collections::HashMap, os::windows::process::CommandExt, thread, time::Duration};

use serde::Serialize;
use windows::{
    core::PCWSTR,
    Win32::{
        Devices::Display::{
            DestroyPhysicalMonitor, GetNumberOfPhysicalMonitorsFromHMONITOR,
            GetPhysicalMonitorsFromHMONITOR, GetVCPFeatureAndVCPFeatureReply, SetVCPFeature,
            PHYSICAL_MONITOR,
        },
        Foundation::{BOOL, HANDLE, LPARAM, RECT, TRUE},
        Graphics::Gdi::{
            EnumDisplayDevicesW, EnumDisplayMonitors, GetMonitorInfoW, DISPLAY_DEVICEW, HDC,
            HMONITOR, MONITORINFO, MONITORINFOEXW,
        },
        UI::WindowsAndMessaging::EDD_GET_DEVICE_INTERFACE_NAME,
    },
};

pub const VCP_BRIGHTNESS: u8 = 0x10;
pub const VCP_CONTRAST: u8 = 0x12;
pub const VCP_VOLUME: u8 = 0x62;
pub const VCP_POWER: u8 = 0xD6;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
pub enum MonitorKind {
    Ddc,
    Wmi,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub id: String,
    pub name: String,
    pub brightness: u32,
    pub max_brightness: u32,
    pub contrast: Option<u32>,
    pub volume: Option<u32>,
    pub supports_power: bool,
    pub kind: MonitorKind,
}

/// Owned physical monitor handle; destroyed on drop so refreshes never leak handles.
pub struct PhysHandle(HANDLE);
// SAFETY: a dxva2 physical monitor handle is an opaque token usable from any thread;
// each handle is owned by exactly one worker thread at a time.
unsafe impl Send for PhysHandle {}
impl Drop for PhysHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyPhysicalMonitor(self.0);
        }
    }
}

pub struct Device {
    pub info: MonitorInfo,
    pub handle: Option<PhysHandle>, // None => WMI internal panel
    /// False when a known monitor is attached but did not answer (e.g. still waking up);
    /// `info` then holds its last known values.
    pub responsive: bool,
}

fn wide_to_string(w: &[u16]) -> String {
    let end = w.iter().position(|&c| c == 0).unwrap_or(w.len());
    String::from_utf16_lossy(&w[..end]).trim().to_string()
}

fn get_vcp(h: HANDLE, code: u8) -> Option<(u32, u32)> {
    for attempt in 0..2 {
        let (mut cur, mut max) = (0u32, 0u32);
        let ok = unsafe { GetVCPFeatureAndVCPFeatureReply(h, code, None, &mut cur, Some(&mut max)) };
        if ok != 0 {
            return Some((cur, max));
        }
        if attempt == 0 {
            thread::sleep(Duration::from_millis(40));
        }
    }
    None
}

unsafe extern "system" fn enum_cb(h: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    (*(data.0 as *mut Vec<HMONITOR>)).push(h);
    TRUE
}

/// `\\.\DISPLAY1` -> device-interface paths of attached monitors, normalised to the
/// WMI InstanceName form `DISPLAY\GSM5B7F\5&ABC&0&UID4352` (upper case).
fn interface_ids(adapter: &[u16]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for i in 0.. {
        let mut dd = DISPLAY_DEVICEW { cb: std::mem::size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
        let ok = unsafe {
            EnumDisplayDevicesW(PCWSTR(adapter.as_ptr()), i, &mut dd, EDD_GET_DEVICE_INTERFACE_NAME)
        };
        if !ok.as_bool() {
            break;
        }
        // \\?\DISPLAY#GSM5B7F#5&abc&0&UID4352#{e6f07b5f-...}
        let path = wide_to_string(&dd.DeviceID);
        let key = path
            .trim_start_matches(r"\\?\")
            .rsplit_once('#')
            .map(|(a, _)| a.replace('#', "\\").to_uppercase())
            .unwrap_or_default();
        out.push((key, wide_to_string(&dd.DeviceString)));
    }
    out
}

/// WMI friendly names (from EDID) and internal-panel brightness, keyed by normalised instance.
struct WmiData {
    names: HashMap<String, String>,
    internal: Option<(String, u32)>,
}

fn wmi_key(instance: &str) -> String {
    let s = instance.to_uppercase();
    match s.rsplit_once('_') {
        Some((a, b)) if b.chars().all(|c| c.is_ascii_digit()) => a.to_string(),
        _ => s,
    }
}

fn query_wmi() -> WmiData {
    use wmi::{COMLibrary, Variant, WMIConnection};
    let mut data = WmiData { names: HashMap::new(), internal: None };
    // Own thread => own COM apartment, never clashes with the UI thread's STA.
    let Ok(com) = COMLibrary::new() else { return data };
    let Ok(conn) = WMIConnection::with_namespace_path("root\\WMI", com) else { return data };

    if let Ok(rows) = conn.raw_query::<HashMap<String, Variant>>("SELECT InstanceName, UserFriendlyName FROM WmiMonitorID") {
        for row in rows {
            let (Some(Variant::String(inst)), Some(Variant::Array(chars))) =
                (row.get("InstanceName"), row.get("UserFriendlyName"))
            else { continue };
            let name: String = chars
                .iter()
                .filter_map(|v| match v {
                    Variant::UI2(c) => Some(*c as u32),
                    Variant::UI1(c) => Some(*c as u32),
                    Variant::I4(c) => Some(*c as u32),
                    _ => None,
                })
                .take_while(|&c| c != 0)
                .filter_map(char::from_u32)
                .collect();
            if !name.trim().is_empty() {
                data.names.insert(wmi_key(inst), name.trim().to_string());
            }
        }
    }
    if let Ok(rows) = conn.raw_query::<HashMap<String, Variant>>("SELECT InstanceName, CurrentBrightness FROM WmiMonitorBrightness") {
        if let Some(row) = rows.into_iter().next() {
            if let (Some(Variant::String(inst)), Some(Variant::UI1(b))) = (row.get("InstanceName"), row.get("CurrentBrightness")) {
                data.internal = Some((wmi_key(inst), *b as u32));
            }
        }
    }
    data
}

fn probe(h: PhysHandle, id: String, name: String, known: Option<&MonitorInfo>) -> Option<Device> {
    let handle = h.0;
    let Some((brightness, max)) = get_vcp(handle, VCP_BRIGHTNESS) else {
        let info = MonitorInfo { name, ..known?.clone() };
        return Some(Device { info, handle: Some(h), responsive: false });
    };
    let info = MonitorInfo {
        id,
        name,
        brightness,
        max_brightness: max.max(1),
        contrast: get_vcp(handle, VCP_CONTRAST).map(|v| v.0).or(known.and_then(|k| k.contrast)),
        volume: get_vcp(handle, VCP_VOLUME).map(|v| v.0).or(known.and_then(|k| k.volume)),
        supports_power: get_vcp(handle, VCP_POWER).is_some() || known.is_some_and(|k| k.supports_power),
        kind: MonitorKind::Ddc,
    };
    Some(Device { info, handle: Some(h), responsive: true })
}

/// Enumerate every controllable monitor. Blocking (DDC probing is slow), probes in parallel.
/// `known` monitors that are attached but silent are kept. The flag is true when any
/// attached external monitor did not answer, i.e. another scan may find more.
pub fn enumerate(known: &[MonitorInfo]) -> (Vec<Device>, bool) {
    let wmi = thread::spawn(query_wmi);

    let mut hmons: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(enum_cb), LPARAM(&mut hmons as *mut _ as isize));
    }

    // (handle, stable id, fallback name, wmi key)
    let mut candidates: Vec<(PhysHandle, String, String, String)> = Vec::new();
    for hmon in hmons {
        let mut mi = MONITORINFOEXW::default();
        mi.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        if !unsafe { GetMonitorInfoW(hmon, &mut mi as *mut _ as *mut MONITORINFO) }.as_bool() {
            continue;
        }
        let adapter = mi.szDevice;
        let ifaces = interface_ids(&adapter);

        let mut n = 0u32;
        if unsafe { GetNumberOfPhysicalMonitorsFromHMONITOR(hmon, &mut n) }.is_err() || n == 0 {
            continue;
        }
        let mut phys = vec![PHYSICAL_MONITOR::default(); n as usize];
        if unsafe { GetPhysicalMonitorsFromHMONITOR(hmon, &mut phys) }.is_err() {
            continue;
        }
        for (i, pm) in phys.iter().enumerate() {
            let (key, dev_string) = ifaces.get(i).cloned().unwrap_or_default();
            let desc_buf = pm.szPhysicalMonitorDescription; // copy out of packed struct
            let desc = wide_to_string(&desc_buf);
            let fallback = if !dev_string.is_empty() && !dev_string.starts_with("Generic") { dev_string } else { desc };
            let id = if key.is_empty() { format!("{}#{i}", wide_to_string(&adapter)) } else { key.clone() };
            candidates.push((PhysHandle(pm.hPhysicalMonitor), id, fallback, key));
        }
    }

    let wmi = wmi.join().unwrap_or(WmiData { names: HashMap::new(), internal: None });

    let internal_id = wmi.internal.as_ref().map(|(key, _)| key.clone());
    let probed: Vec<(bool, Option<Device>)> = thread::scope(|s| {
        let jobs: Vec<_> = candidates
            .into_iter()
            .map(|(h, id, fallback, key)| {
                let name = wmi.names.get(&key).cloned().unwrap_or(fallback);
                let known = known.iter().find(|m| m.id == id && m.kind == MonitorKind::Ddc);
                let external = internal_id.as_ref() != Some(&id);
                // Handle moves into the probe; dropped (destroyed) if not DDC-capable.
                (external, s.spawn(move || probe(h, id, name, known)))
            })
            .collect();
        jobs.into_iter().map(|(external, j)| (external, j.join().ok().flatten())).collect()
    });
    let silent = probed.iter().any(|(external, d)| *external && !d.as_ref().is_some_and(|d| d.responsive));
    let mut devices: Vec<Device> = probed.into_iter().filter_map(|(_, d)| d).collect();

    if let Some((key, b)) = wmi.internal {
        if !devices.iter().any(|d| d.info.id == key) {
            devices.insert(0, Device {
                info: MonitorInfo {
                    name: wmi.names.get(&key).cloned().unwrap_or_else(|| "Dahili ekran".into()),
                    id: key,
                    brightness: b,
                    max_brightness: 100,
                    contrast: None,
                    volume: None,
                    supports_power: false,
                    kind: MonitorKind::Wmi,
                },
                handle: None,
                responsive: true,
            });
        }
    }
    (devices, silent)
}

/// Read the current value of one VCP code (DDC only).
pub fn read(dev: &Device, code: u8) -> Option<u32> {
    dev.handle.as_ref().and_then(|h| get_vcp(h.0, code)).map(|v| v.0)
}

/// Write one VCP value (or WMI brightness). Retries transient DDC failures.
pub fn write(dev: &Device, code: u8, value: u32) -> bool {
    match &dev.handle {
        Some(h) => {
            for attempt in 0..3 {
                if unsafe { SetVCPFeature(h.0, code, value) } != 0 {
                    return true;
                }
                thread::sleep(Duration::from_millis(40 * (attempt + 1)));
            }
            false
        }
        None if code == VCP_BRIGHTNESS => {
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            // Absolute path: Command::new("powershell") would search the app folder first.
            let system_root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
            let powershell = std::path::Path::new(&system_root)
                .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
            std::process::Command::new(powershell)
                .args(["-NoProfile", "-NonInteractive", "-Command",
                    &format!("(Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightnessMethods | Select-Object -First 1 | Invoke-CimMethod -MethodName WmiSetBrightness -Arguments @{{Timeout=1;Brightness={value}}}) | Out-Null")])
                .creation_flags(CREATE_NO_WINDOW)
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        }
        None => false,
    }
}
