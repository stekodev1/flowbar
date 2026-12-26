# CONTEXT.md — Flowbar

* **Proyecto:** Flowbar — reemplazo integrado de barra de tareas Windows 11 + Spotlight (`Win+Espacio`), basado en DirectComposition/Direct2D en Rust (GPL-3.0).
* **Stack:** Rust (Cargo workspace), `windows = "0.62.2"`, Direct2D/DirectWrite/DirectComposition, `serde`, `toml`. Sin WebView ni telemetría.
* **Comandos clave:**
  * Tests: `cargo test --workspace --locked`
  * Build rápido: `cargo build --profile fast --locked -p smooth-shell`
  * Build final: `cargo build --release --locked -p smooth-shell`
  * Instalar permanente (arranque instantáneo): `target\release\flowbar.exe --install`
  * Cerrar: `flowbar.exe --quit` | Restaurar Windows: `flowbar.exe --restore`
* **Rutas críticas:**
  * `crates/core/src/`: `lib.rs` (`APP = "Flowbar"`), `config.rs` (defaults limpios Split/compact/sin notis/sin updater), `layout.rs`, `pl.txt`.
  * `crates/platform/src/`: `keys.rs` (`Win` Inicio + `Win+Espacio` Spotlight), `stats.rs` (GPU NVIDIA `nvml.dll`), `media.rs` (SMTC + Spotify VoiceMeeter), `tray.rs`, `taskbar.rs`.
  * `crates/shell/src/`: `app.rs` (ocultado inmediato al arrancar), `install.rs` (`Programs\Flowbar` + `StartupDelayInMSec = 0`), `views/{bar,start,home,quick,widgets,menu,settings}.rs`.
  * Datos/config: `%LOCALAPPDATA%\Flowbar\config.toml` | Binario: `%LOCALAPPDATA%\Programs\Flowbar\flowbar.exe`.
* **Convenciones y Estado actual:**
  * Toda cadena `tr("...")` requiere entrada en `crates/core/src/pl.txt` (`everything_has_a_translation`).
  * `Win` abre Inicio compacto con búsqueda dentro; `Win+Espacio` abre Spotlight; clic en fecha abre Home (calendario/timer/todo); `^` abre bandeja con clic derecho nativo.
  * **Estado:** v1.0.0 rebrandeada a Flowbar, defaults horneados, `--release` instalado y repo listo para GitHub.
