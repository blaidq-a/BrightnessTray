use tray_icon::{
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};

use crate::{app, settings::Settings, tray_scroll};

pub type IconRect = tray_icon::Rect;

pub struct Tray {
    icon: TrayIcon,
    settings: MenuItem,
    refresh: MenuItem,
    autostart: CheckMenuItem,
    exit: MenuItem,
}

impl Tray {
    pub fn new(prefs: &Settings) -> Result<Self, Box<dyn std::error::Error>> {
        let settings = MenuItem::with_id("settings", "", true, None);
        let refresh = MenuItem::with_id("refresh", "", true, None);
        let autostart = CheckMenuItem::with_id("autostart", "", true, prefs.autostart, None);
        let exit = MenuItem::with_id("exit", "", true, None);
        let menu = Menu::with_items(&[
            &settings,
            &refresh,
            &autostart,
            &PredefinedMenuItem::separator(),
            &exit,
        ])?;
        let icon = TrayIconBuilder::new()
            .with_tooltip("BrightnessTray")
            .with_icon(tray_icon::Icon::from_resource(1, None)?)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()?;
        let tray = Self {
            icon,
            settings,
            refresh,
            autostart,
            exit,
        };
        tray.sync(prefs);
        Ok(tray)
    }

    pub fn rect(&self) -> Option<IconRect> {
        self.icon.rect()
    }

    pub fn sync(&self, prefs: &Settings) {
        let (settings, refresh, start, exit) = if prefs.language == "en" {
            ("Settings", "Refresh monitors", "Run at startup", "Quit")
        } else {
            (
                "Ayarlar",
                "Monitörleri yenile",
                "Başlangıçta çalıştır",
                "Çıkış",
            )
        };
        self.settings.set_text(settings);
        self.refresh.set_text(refresh);
        self.autostart.set_text(start);
        self.autostart.set_checked(prefs.autostart);
        self.exit.set_text(exit);
    }
}

pub fn install_handlers() {
    MenuEvent::set_event_handler(Some(std::sync::Arc::new(|event: MenuEvent| {
        app::dispatch(move |app| match event.id.as_ref() {
            "settings" => app.open_settings(),
            "refresh" => app.refresh(),
            "autostart" => app.toggle_autostart(),
            "exit" => {
                let _ = slint::quit_event_loop();
            }
            _ => {}
        });
    })));
    TrayIconEvent::set_event_handler(Some(|event: TrayIconEvent| {
        app::dispatch(move |app| match event {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Down,
                ..
            }
            | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } => app.tray_press(),
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                ..
            } => {
                app.tray_release(rect);
            }
            TrayIconEvent::Enter { rect, .. } | TrayIconEvent::Move { rect, .. } => {
                tray_scroll::set_icon_rect(
                    rect.position.x as i32,
                    rect.position.y as i32,
                    rect.size.width as i32,
                    rect.size.height as i32,
                );
            }
            TrayIconEvent::Leave { .. } => tray_scroll::set_icon_rect(0, 0, 0, 0),
            _ => {}
        });
    }));
}
