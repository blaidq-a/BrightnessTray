use global_hotkey::{hotkey::HotKey, GlobalHotKeyManager};

use crate::{app::App, settings::Settings, worker::average_pct};

#[derive(Default)]
pub struct Hotkeys {
    active: [Option<HotKey>; 2],
    recording: bool,
}

fn parse_shortcuts(settings: &Settings) -> Result<[Option<HotKey>; 2], String> {
    let parse = |value: &str| {
        let value = value.trim();
        if value.is_empty() {
            Ok(None)
        } else {
            value
                .parse::<HotKey>()
                .map(Some)
                .map_err(|error| format!("{value}: {error}"))
        }
    };
    let up = parse(&settings.hotkey_up)?;
    let down = parse(&settings.hotkey_down)?;
    if up.is_some() && up == down {
        return Err("Aynı tuş birleşimi iki kısayola atanamaz.".into());
    }
    Ok([up, down])
}

pub struct Shortcuts {
    manager: GlobalHotKeyManager,
    state: Hotkeys,
}

impl Shortcuts {
    pub fn new() -> global_hotkey::Result<Self> {
        Ok(Self {
            manager: GlobalHotKeyManager::new()?,
            state: Hotkeys::default(),
        })
    }

    pub fn replace(&mut self, settings: &Settings) -> Result<(), String> {
        let next = parse_shortcuts(settings)?;
        let previous = self.state.active;
        if let Err(error) = self.install(next) {
            return match self.install(previous) {
                Ok(()) => Err(error),
                Err(rollback) => Err(format!(
                    "{error}. Önceki kısayollar geri yüklenemedi: {rollback}"
                )),
            };
        }
        Ok(())
    }

    fn install(&mut self, next: [Option<HotKey>; 2]) -> Result<(), String> {
        for active in &mut self.state.active {
            if let Some(key) = *active {
                self.manager
                    .unregister(key)
                    .map_err(|error| error.to_string())?;
                *active = None;
            }
        }
        for (active, next) in self.state.active.iter_mut().zip(next) {
            if let Some(key) = next {
                self.manager
                    .register(key)
                    .map_err(|error| format!("{key}: {error}"))?;
                *active = Some(key);
            }
        }
        Ok(())
    }

    pub fn recording(&mut self, recording: bool, settings: &Settings) -> Result<(), String> {
        self.state.recording = recording;
        if recording {
            self.install([None, None])
        } else {
            self.replace(settings)
        }
    }

    pub fn direction(&self, id: u32) -> Option<i32> {
        if self.state.recording {
            return None;
        }
        self.state
            .active
            .into_iter()
            .zip([1, -1])
            .find_map(|(key, direction)| key.filter(|key| key.id() == id).map(|_| direction))
    }
}

pub fn adjust_brightness(app: &App, direction: i32) {
    let (step, osd_enabled) = {
        let settings = app.prefs.lock().unwrap();
        (settings.step.min(100) as i32, settings.show_osd)
    };
    let monitors = app
        .controller
        .adjust_all_brightness(direction.saturating_mul(step).clamp(-100, 100));
    app.push_monitors(&monitors);
    if osd_enabled && !monitors.is_empty() {
        app.show_osd(average_pct(&monitors));
    }
}
