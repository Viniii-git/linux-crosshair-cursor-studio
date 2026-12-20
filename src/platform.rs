#[derive(Clone, Debug)]
pub struct PlatformInfo {
    pub session: String,
    pub desktop: String,
    pub overlay_possible: bool,
    pub global_pointer_possible: bool,
    pub global_hotkeys_possible: bool,
    pub note: String,
}

impl PlatformInfo {
    pub fn detect() -> Self {
        let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| {
            if std::env::var_os("WAYLAND_DISPLAY").is_some() { "wayland".into() }
            else if std::env::var_os("DISPLAY").is_some() { "x11".into() }
            else { "desconhecido".into() }
        }).to_lowercase();
        let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "desconhecido".into());
        let x11 = session == "x11";
        let wayland = session == "wayland";
        Self {
            session: session.clone(),
            desktop,
            overlay_possible: x11 || wayland,
            global_pointer_possible: x11,
            global_hotkeys_possible: x11,
            note: if wayland {
                "Wayland limita captura global, ocultação do cursor e overlays. Recursos serão habilitados por backend.".into()
            } else if x11 {
                "X11 permite o backend global planejado, sujeito às permissões e ao compositor.".into()
            } else {
                "Ambiente gráfico não identificado; usando apenas o preview local.".into()
            },
        }
    }
}
