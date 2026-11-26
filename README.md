# Emerald Node — native shell

Tauri v2 (Rust + system webview) shell around the Red Queen node workspace.
The face is `dist/index.html` — the workspace HTML, copied word for word,
unchanged. Fully offline: the page makes zero network requests, and the
shell exposes no commands to the page.

## Layout

- `src-tauri/` — the Rust crate (Cargo.toml, build.rs, tauri.conf.json, src/main.rs)
- `dist/index.html` — the workspace page, byte-identical to the artifact export
- `emerald-node.svg` — the app icon (deep green field, emerald gem, three nodes)
- `emerald-node.desktop` — launcher, installed to `~/.local/share/applications/`

## Build (on metal, lotus-petal)

Needs one sudo step first — the WebKit dev libraries:

    sudo apt install libwebkit2gtk-4.1-dev librsvg2-dev libayatana-appindicator3-dev

Then:

    cd ~/emerald-node/src-tauri
    cargo build --release

## Install (after the build)

    cp ~/emerald-node/src-tauri/target/release/emerald-node ~/emerald-node/emerald-node
    mkdir -p ~/.local/share/icons/hicolor/scalable/apps ~/.local/share/applications
    cp ~/emerald-node/emerald-node.svg ~/.local/share/icons/hicolor/scalable/apps/
    cp ~/emerald-node/emerald-node.desktop ~/.local/share/applications/
    update-desktop-database ~/.local/share/applications 2>/dev/null || true

Then double-click the Emerald Node icon in the app launcher. No browser involved.

## Checklist (Programming Bible, run 2026-11-18)

- Loop: defined (native shell, no browser chrome), smallest course (Tauri v2
  scaffold, HTML untouched), tested (manifest resolves, configs parse,
  build + launch proven on metal before calling it done).
- Version drift: new project, Tauri v2 throughout (tauri 2.12.7 resolved).
- COS G: minimal main.rs, no unwraps on user input, no daemons, nothing deleted.
- MDI T & LRR: missing deps named (libwebkit2gtk-4.1-dev etc., sudo apt);
  CSP allows the page's inline script/style and blocks all network
  (`connect-src 'none'`); window 1600x1000, min 900x600.
- SCNP: no shell commands exposed to the page, no secrets, no runtime network.
- Pop-out confirmed 2026-11-18 ~14:22 by Elaina's tap in the app: board-mode
  breadboard opened in its own window, live-linked to the main window, full
  run green (7 nodes), wiring and wire-delete working there.

## Pop-out fix (2026-11-18)
- Bug: in the app, Pop out never opened a second window — Tauri blocks
  `window.open()` by default and the shell had no handler, so the page fell
  back to Focus mode. (Firefox was unaffected.)
- Fix: the main window moved from `tauri.conf.json` into `src/main.rs`
  (`WebviewWindowBuilder`, label `main`, 1600x1000, min 900x600) with an
  `on_new_window` handler that allows only `about:blank` and denies the
  rest. The popup webview is related to the opener, so the page draws into
  it exactly like in a browser. No page change; no new dependency.
- Bible checklist: V — `on_new_window` / `NewWindowResponse` verified in
  the installed tauri 2.12.7 crate source and wry 0.57.3 (related view on
  Allow); no dependency changes. COS G — config window removed and
  recreated in code with the same label/size/title; `cargo build` clean;
  main.rs still tiny. MDI T / LRR / SCNP / HNSI / DCSR / TOKENS — n/a.
- Build: 1m 02s on metal, binary 8,617,480 bytes, sha256 `16a4dda0…`.
  Relaunched pid 1287394, main window verified open by screenshot.
  Note: launching the app over SSH needs `WAYLAND_DISPLAY=wayland-1`
  and `XDG_RUNTIME_DIR=/run/user/1000` or GTK init fails.
- Pop-out click confirmed 2026-11-18 ~14:22 by Elaina's tap in the app:
  board-mode window opened, live-linked, full run green (7 nodes).

## Shell handler update — board-mode pop-out (2026-11-18)
- The repaired page no longer opens a blank window for Pop out; it re-opens
  this same page with #breadboard, so in the app the URL is
  tauri://localhost/index.html#breadboard. The old handler (about:blank
  only) would have denied it and Pop out would have fallen back to Focus
  mode, so the handler now also allows scheme tauri + host localhost (any
  fragment) and still denies everything else. No new dependency, no page
  change in the shell; main.rs sha256 `e433206e…` (VM = metal).
- Bible checklist run (2026-11-18): 0. Loop — defined in one sentence
  above; smallest course (one extra allow condition); test = cargo build
  --release on metal + relaunch + screenshot, must pass before the binary
  ships. 1. V — no version markers; tauri 2.12.7 API unchanged, no new
  deps, no Dart. 2. COS G — no new panic paths (scheme()/host_str() are
  infallible); no orphans (about:blank branch kept); syntax via cargo
  build; main.rs ~45 lines, well under the 500-line ratchet; no new
  background tasks. 3. MDI T & LRR — no new imports/deps; config
  untouched; logic is one allowlist condition, fragment unrestricted by
  design (still our own page). 4. SCNP — allowlist is same-origin only
  (own page or blank); external URLs still denied; no secrets, no
  network. 5. TOKENS — n/a.

## Starter tutorial replaces section 3 (2026-11-18)
- The six "Put it on metal" step rows are gone. Section 3 is now a starter
  tutorial: cards "This is how you connect", "This is how you delete",
  "This is how the pop out functions", plus add-a-node, run-the-graph, and
  move/zoom/resize. Pop out and Run cards have Try it buttons wired to the
  real controls. Metal info kept as the closing panel (backup first, USB,
  first-run check, three landing doors) with the sandwich diagram and the
  manifest download.
- Page export sha256 `da11ff70…` (76,423 bytes); GitHub commit `88d4b50`,
  live 200. Board-mode CSS hides `.tutorial` in the popped-out window.
- Sync state 2026-11-18 ~14:23: page `da11ff70…` at every destination
  (artifact export, VM dist, metal `~/node-workspace.html`, metal dist,
  GitHub live); shell `main.rs` `e433206e…` (VM = metal); binary
  `6a32bd77…` installed and running (pid 1296004).
