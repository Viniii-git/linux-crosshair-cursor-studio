use std::{sync::mpsc::Sender, thread};

/// Inicia a captura global do M5 em X11.
///
/// No protocolo X11, o botão lateral M5 normalmente é o botão 9.
/// A variável CROSSHAIR_M5_BUTTON permite ajustar o número quando o
/// fabricante ou o remapeamento do mouse usar outra numeração.
pub fn start_m5_listener(x11_session: bool, tx: Sender<()>) {
    if !x11_session {
        return;
    }

    thread::spawn(move || {
        let Ok((connection, screen_number)) = x11rb::connect(None) else {
            return;
        };
        let root = connection.setup().roots[screen_number].root;
        let button = std::env::var("CROSSHAIR_M5_BUTTON")
            .ok()
            .and_then(|value| value.parse::<u8>().ok())
            .unwrap_or(9);

        use x11rb::connection::Connection;
        use x11rb::protocol::xproto::{
            ButtonPressEvent, ConnectionExt, EventMask, GrabMode, ModMask,
        };

        if connection
            .grab_button(
                false,
                root,
                EventMask::BUTTON_PRESS,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
                x11rb::NONE,
                x11rb::NONE,
                button.into(),
                ModMask::ANY,
            )
            .is_err()
        {
            return;
        }
        if connection.flush().is_err() {
            return;
        }

        loop {
            let Ok(event) = connection.wait_for_event() else {
                break;
            };
            if let x11rb::protocol::Event::ButtonPress(ButtonPressEvent { detail, .. }) = event {
                if detail == button {
                    let _ = tx.send(());
                }
            }
        }
    });
}
