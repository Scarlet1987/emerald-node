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

#[tauri::command]
fn save_graph_dialog(_app: tauri::AppHandle, content: String) -> Result<Option<String>, String> {
    // The native portal dialog freezes this app, so use zenity instead: it is
    // a separate process, so the app stays responsive while the dialog is open,
    // and it cannot modal-block the main window.
    let output = std::process::Command::new("zenity")
        .args([
            "--file-selection",
            "--save",
            "--confirm-overwrite",
            "--filename=red-queen-graph.json",
            "--title=Save graph",
        ])
        .output()
        .map_err(|e| format!("Could not open the save dialog: {e}"))?;
    if !output.status.success() {
        return Ok(None); // cancelled
    }
    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if path.is_empty() {
        return Ok(None);
    }
    std::fs::write(&path, content).map_err(|e| e.to_string())?;
    Ok(Some(path))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![save_graph_dialog])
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
