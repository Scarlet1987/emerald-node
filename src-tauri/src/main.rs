// Emerald Node — Red Queen node workspace (breadboard) as a native app.
// The face is the workspace HTML, served from the local dist folder.
// No network, no commands exposed to the page: the shell only shows the page.
//
// Pop-out (2026-11-18): the page opens the breadboard with window.open().
// Tauri blocks window.open() by default, so the main window is built here
// — not in tauri.conf.json — to attach an on_new_window handler.
// REPAIR (2026-11-18, board-mode pop-out): Pop out no longer opens a blank
// window to draw into; it re-opens THIS page in the new window with
// #breadboard, in a board-only mode (state syncs via postMessage +
// BroadcastChannel). So the handler now allows the app's own page URL
// (scheme tauri, host localhost, any fragment) as well as about:blank —
// and still denies everything else.
use tauri::{utils::config::WebviewUrl, webview::WebviewWindowBuilder};

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("Emerald Node")
                .inner_size(1600.0, 1000.0)
                .min_inner_size(900.0, 600.0)
                .resizable(true)
                .on_new_window(|url, _features| {
                    // Allow the board-mode pop-out (this page again, #breadboard),
                    // a blank window, and the real Red Queen face from the
                    // orchestrator (http://127.0.0.1:7790/) — Run opens the
                    // face, so it has to be allowed through. Deny everything else.
                    let own_page = url.scheme() == "tauri" && url.host_str() == Some("localhost");
                    let face = url.scheme() == "http"
                        && url.host_str() == Some("127.0.0.1")
                        && url.port() == Some(7790);
                    if url.as_str() == "about:blank" || own_page || face {
                        tauri::webview::NewWindowResponse::Allow
                    } else {
                        tauri::webview::NewWindowResponse::Deny
                    }
                })
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Emerald Node");
}
