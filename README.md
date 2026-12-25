# Flugabwehr

[![CI](https://github.com/Dimitri-Ingenieur/flugabwehr/actions/workflows/ci.yml/badge.svg)](https://github.com/Dimitri-Ingenieur/flugabwehr/actions/workflows/ci.yml)
[![Lizenz: MIT](https://img.shields.io/badge/Lizenz-MIT-blue.svg)](LICENSE)

![Flugabwehr – Spielszene mit Kanone, Flugzeugen, Geschossen und Explosion](docs/screenshot.png)

Ein kleines 2D-Arcade-Spiel in Rust mit Macroquad: Feindliche Flugzeuge fallen
frontal und rein senkrecht von oben nach unten. Eine Kanone am Boden wird mit
den Pfeiltasten gedreht und schießt mit der Leertaste. Treffer lassen das
Flugzeug in einer Partikelexplosion vergehen und bringen Punkte. Nach drei
Landungen ist das Spiel vorbei.

## Voraussetzungen

- Linux mit X11 und OpenGL-Runtime-Bibliotheken
- Rust und Cargo (Edition 2021) – nur für den Build aus dem Quellcode; das
  vorgebaute Release-Archiv läuft ohne Rust
- Für den ersten Build ist eine Verbindung zu crates.io nötig, um Macroquad
  und seine Abhängigkeiten zu laden; danach läuft das Spiel ohne Netzwerk.

## Starten

### Aus dem Quellcode

```bash
cargo run --release
```

Alternativ lässt sich nach `cargo build --release` das Binary direkt starten:

```bash
./target/release/flugabwehr
```

### Aus dem Release-Archiv

Fertige Linux-Builds werden bei jedem Tag automatisch über GitHub Actions
gebaut und auf der
[Releases-Seite](https://github.com/Dimitri-Ingenieur/flugabwehr/releases)
veröffentlicht.

Das Archiv lässt sich auch lokal erzeugen – `scripts/package-release.sh` baut
es für Linux x86_64:

```bash
./scripts/package-release.sh
# -> dist/flugabwehr-0.1.0-linux-x86_64.tar.gz (+ .sha256)
tar xzf dist/flugabwehr-0.1.0-linux-x86_64.tar.gz
./flugabwehr-0.1.0-linux-x86_64/flugabwehr
```

Das Archiv enthält das Binary, `README.md` und `LICENSE`; `dist/` wird nicht
versioniert.

## Steuerung

| Taste | Wirkung |
| --- | --- |
| Pfeiltaste links / rechts | Kanone nach links / rechts drehen (maximal ±80° um die Senkrechte) |
| Leertaste | Feuern; gedrückt halten erzeugt Dauerfeuer im festen Takt |
| `R` oder `Enter` | Neustart (jederzeit, auch im Game Over) |
| `Esc` | Spiel beenden |

## Regeln

- Jedes getroffene Flugzeug bringt **10 Punkte**.
- Flugzeuge fliegen nicht seitlich: Sie fallen mit konstanter horizontaler
  Position von oben nach unten.
- Landet ein Flugzeug am Boden, zählt das als Landung. Bei **3 Landungen** ist
  das Spiel vorbei (Game Over).
- Die Schwierigkeit steigt mit der Zeit: Flugzeuge erscheinen schneller und
  fallen zunehmend schneller.
- Nach dem Game Over startet `R` oder `Enter` sofort ein neues Spiel mit einem
  frischen Zufallsverlauf.

## Tests

```bash
cargo test
```

Alle Spiellogik-Tests laufen ohne Display, weil die Regeln in `src/game.rs`
unabhängig von der Darstellung getestet werden.

## Projektaufbau

- `src/main.rs` – Fensterkonfiguration, Hauptschleife, Tastaturabfrage und
  Neustart/Beenden
- `src/game.rs` – sämtliche Spiellogik (Zustand, Bewegung, Kollisionen,
  deterministischer Zufallsgenerator) inklusive Unit-Tests
- `src/render.rs` – sämtliche Zeichenfunktionen für Himmel, Boden, Kanone,
  Flugzeuge, Geschosse, Partikel und HUD
- `Cargo.toml` / `Cargo.lock` – Paket und Abhängigkeiten
- `docs/design.md` – Designdokument mit Regeln und technischer Architektur
- `docs/screenshot.png` – Screenshot der Spielszene oben
- `scripts/package-release.sh` – baut das Release-Archiv unter `dist/`
- `.github/workflows/ci.yml` – CI-Prüfungen (Formatierung, Clippy, Tests,
  Release-Build)
- `.github/workflows/release.yml` – baut das Archiv bei Tags und veröffentlicht
  es als GitHub-Release
- `.github/dependabot.yml` – monatliche Aktualisierungsvorschläge für Cargo und
  GitHub Actions
- `LICENSE` – MIT-Lizenz

## Hinweise

- Es gibt **keinen Sound**.
- Es werden **keine externen Assets** verwendet; alle Grafiken werden
  prozedural gezeichnet.
- Es gibt **keine Highscores** und keine Speicherung von Spielständen.

## Lizenz

MIT – siehe [LICENSE](LICENSE). Copyright (c) 2026 Dimitri-Ingenieur.
