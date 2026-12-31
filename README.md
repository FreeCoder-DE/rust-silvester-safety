# Rust Silvester Safety Controller (`silvester_safety_controller.rs`)

Ein speichersicherer **Silvester-Zündsequenz- und Sicherheits-Controller** in **Rust**, der vor jeder Zündung automatisch die Feuerwerkskategorie (`F1`, `F2`, `F4`), den gesetzlichen Mindestabstand und die aktuelle Windgeschwindigkeit überprüft.

## Features
- **Sichere Fehlerbehandlung (`Result<T, E>`):** Blockiert unsichere Zündungen zuverlässig mit klaren Warn- und Abbruchmeldungen.
- **Kategorie-Validierung (`enum` & `match`):** Unterscheidet strikt zwischen Jugendfeuerwerk (`F1`), Silvesterfeuerwerk (`F2`) und verbotenem Großfeuerwerk (`F4`).
- **Umwelt-Check:** Bricht Raketenstarts bei zu starkem Wind (`> 35 km/h`) automatisch ab.

## Kompilieren & Ausführen
```bash
rustc -O silvester_safety_controller.rs
./silvester_safety_controller
```
