# Flugabwehr Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ein spielbares 2D-Arcade-Spiel „Flugabwehr“ in Rust/Macroquad bauen: feindliche Flugzeuge fallen frontal und rein senkrecht von oben nach unten, eine Kanone am Boden wird mit den Pfeiltasten gedreht und schießt mit der Leertaste; Treffer explodieren, nach drei Landungen ist Game Over.

**Architecture:** Reine, headless testbare Spiellogik in `src/game.rs` (Zustand, Bewegung, Kollisionen, deterministischer PRNG) getrennt von der Macroquad-Darstellung in `src/render.rs` und einer dünnen Fenster-/Eingabeschleife in `src/main.rs`. Alle Logiktests laufen ohne Display.

**Tech Stack:** Rust 1.96 (Edition 2021), Cargo, Macroquad 0.4.16, X11/OpenGL (Runtime-Bibliotheken vorhanden), ImageMagick `import` und `python-xlib`/XTEST für die manuelle E2E-Prüfung.

**Spec:** `docs/superpowers/specs/2026-12-25-flugabwehr-design.md`

## Global Constraints

- Plattform Linux/X11; Projekt direkt in `/home/dima/Testumgebung`; Paketname `flugabwehr`, Edition 2021.
- Einzige Abhängigkeit: `macroquad = "0.4.16"`; keine weiteren Crates; Audio-Feature nicht verwenden.
- Kein `sudo`, keine System-Entwicklungspakete, kein Netzwerk zur Laufzeit, keine externen Assets, kein Sound, keine Persistenz.
- `src/game.rs` importiert nichts aus Macroquad; alle Logiktests laufen headless.
- Fenster 960×720, Titel `FLUGABWEHR`, nicht resizable; logische Fläche `VIEW_W = 960`, `VIEW_H = 720`, `GROUND_Y = 660`.
- Pro Frame gilt `dt = clamp_dt(get_frame_time())`, `DT_MAX = 0.05`.
- Spielregeln: Kanone ±80° um die Senkrechte, 150°/s; Leertaste mit 0,18 s Cooldown (halten = Dauerfeuer); Geschosse 700 px/s, Radius 5; Flugzeuge fallen nur senkrecht (`x` konstant) und werden von vorne gesehen; 3 Landungen → Game Over; 10 Punkte pro Treffer; 20 Partikel pro Explosion.
- Oberfläche deutsch, nur ASCII: `PUNKTE: {score}`, `LANDUNGEN: {landed}/3`, `GAME OVER`, `3 FLUGZEUGE GELANDET`, `R: NEUSTART | ESC: BEENDEN`, `PFEILTASTEN: DREHEN | LEERTASTE: FEUERN | R: NEUSTART | ESC: BEENDEN`.
- Jede Task endet mit grünem Testlauf (soweit Tests betroffen) und einem Commit nur der in der Task genannten Dateien.
- `cargo test` und `cargo build --release` müssen am Ende sauber durchlaufen; der erste Build darf crates.io kontaktieren.

## Review Focus

1. **Fenster-Hänger / großes Frame-Intervall:** Ein Frame-Hitch darf weder Landungen überspringen noch Geschosse durch Flugzeuge tunneln. Gepinnt durch `clamp_dt_handles_hitches_and_bad_values` (Task 2) und `hit_detected_at_max_frame_step` (Task 6).
2. **Leertaste halten:** Dauerfeuer muss im 0,18-s-Takt erzeugt werden – nicht ein Schuss pro Frame und nicht nur beim ersten Drücken. Gepinnt durch `holding_fire_uses_cooldown_not_one_bullet_per_frame` (Task 3).
3. **Mehrere Landungen im selben Frame:** `landed` darf nie über 3 steigen; beim Erreichen von 3 geht das Spiel in Game Over. Gepinnt durch `multiple_landings_same_frame_never_exceed_three` (Task 5).
4. **Treffer und Landung im selben Frame:** Kollision wird vor Landung geprüft; ein im letzten Moment getroffenes Flugzeug zählt als Abschuss, nicht als Landung. Gepinnt durch `hit_takes_priority_over_landing_in_same_frame` (Task 6).
5. **Neustart aus GameOver oder vollem Spiel:** Alte Flugzeuge, Geschosse, Partikel und Timer verschwinden; das Spiel läuft sofort wieder in `Playing`; ein neuer Seed erzeugt einen anderen Zufallsverlauf. Gepinnt durch `restart_clears_state_and_resumes` (Task 5), `restart_clears_particles_and_resumes` (Task 6) und die R/Enter-E2E-Prüfung (Task 8).

## File Structure

- `Cargo.toml`, `Cargo.lock`, `.gitignore` – Paket, Abhängigkeit, Build-Ignorierungen.
- `src/main.rs` – Macroquad-Fensterkonfiguration, Hauptschleife, Tastaturabfrage, Seed, Neustart/Beenden.
- `src/game.rs` – sämtliche Spiellogik, Konstanten, PRNG und Inline-Unit-Tests; keine Macroquad-Importe.
- `src/render.rs` – sämtliche Zeichenfunktionen (Himmel, Sterne, Boden, Kanone, Flugzeuge, Geschosse, Partikel, HUD, Blitz, Overlay).
- `README.md` – deutschsprachige Anleitung.
- `docs/superpowers/specs/2026-12-25-flugabwehr-design.md` – abgenommene Design-Doku.
- `docs/superpowers/plans/2026-12-25-flugabwehr.md` – dieser Plan.

---

### Task 1: Projektgerüst, `Vec2` und `Rng`

**Files:**
- Create: `.gitignore`, `Cargo.toml`, `src/main.rs`, `src/game.rs`
- Commit: `docs/superpowers/specs/2026-12-25-flugabwehr-design.md`, `docs/superpowers/plans/2026-12-25-flugabwehr.md`

**Interfaces:**
- Consumes: nichts.
- Produces:
  - Cargo-Paket `flugabwehr`, Edition 2021, Abhängigkeit `macroquad = "0.4.16"`.
  - `src/game.rs`: `pub struct Vec2 { pub x: f32, pub y: f32 }` mit `pub const fn new(x: f32, y: f32) -> Self`, `pub fn length(self) -> f32`, `pub fn length_sq(self) -> f32`, `pub fn dist_sq(self, other: Vec2) -> f32`, `impl Add`, `impl Sub`, `impl Mul<f32>` (jeweils `Output = Vec2`); `#[derive(Debug)] pub struct Rng` mit `pub fn new(seed: u64) -> Self`, `pub fn next_u64(&mut self) -> u64`, `pub fn next_f32(&mut self) -> f32`, `pub fn range_f32(&mut self, lo: f32, hi: f32) -> f32`, `pub fn range_usize(&mut self, upper: usize) -> usize`.
  - `src/main.rs`: `fn window_conf() -> Conf` (Titel `FLUGABWEHR`, 960×720, `window_resizable: false`), minimaler Loop mit `clear_background(BLACK)` und `mod game;`.

- [ ] **Step 1: Git-Repo initialisieren und Doku/Plan committen**

```bash
git init
printf '/target\n' > .gitignore
git add -- .gitignore docs/superpowers/specs/2026-12-25-flugabwehr-design.md docs/superpowers/plans/2026-12-25-flugabwehr.md
git commit -m "docs: add Flugabwehr design and implementation plan"
```

- [ ] **Step 2: Cargo-Projekt und minimales Fenster anlegen**

Cargo.toml:

```toml
[package]
name = "flugabwehr"
version = "0.1.0"
edition = "2021"

[dependencies]
macroquad = "0.4.16"
```

`src/main.rs` deklariert `mod game;`, definiert `window_conf()` mit den Werten aus dem Design und startet `#[macroquad::main(window_conf)] async fn main()` mit einer Endlosschleife aus `clear_background(BLACK); next_frame().await;`. `src/game.rs` ist zunächst leer.

- [ ] **Step 3: Fehlschlagende Tests für `Vec2` und `Rng` schreiben**

In `src/game.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vec2_length_and_arithmetic() {
        let a = Vec2::new(3.0, 4.0);
        assert_eq!(a.length(), 5.0);
        assert_eq!(a.length_sq(), 25.0);
        assert_eq!(a.dist_sq(Vec2::new(0.0, 0.0)), 25.0);
        assert_eq!(a + Vec2::new(1.0, 1.0), Vec2::new(4.0, 5.0));
        assert_eq!(a - Vec2::new(1.0, 1.0), Vec2::new(2.0, 3.0));
        assert_eq!(a * 2.0, Vec2::new(6.0, 8.0));
    }

    #[test]
    fn rng_is_deterministic_and_bounded() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
        let mut other = Rng::new(43);
        assert_ne!(Rng::new(42).next_u64(), other.next_u64());
        assert_ne!(Rng::new(0).next_u64(), 0);

        let mut r = Rng::new(7);
        for _ in 0..1000 {
            let f = r.next_f32();
            assert!((0.0..1.0).contains(&f));
            let x = r.range_f32(-2.0, 5.0);
            assert!((-2.0..5.0).contains(&x));
            assert!(r.range_usize(3) < 3);
        }
        assert_eq!(r.range_f32(4.0, 4.0), 4.0);
    }
}
```

- [ ] **Step 4: Tests laufen lassen und Fehlschlag bestätigen**

Run: `cargo test`
Expected: Kompilierfehler, weil `Vec2` und `Rng` noch nicht existieren.

- [ ] **Step 5: `Vec2` und `Rng` in `src/game.rs` implementieren**

`Vec2` ist ein `#[derive(Debug, Clone, Copy, PartialEq)]`-Struct mit den genannten Methoden und Operator-Impls. `Rng` ist xorshift64*: `Rng::new(seed)` setzt `state = seed ^ 0x9E37_79B9_7F4A_7C15` und macht ihn bei 0 auf `0x9E37_79B9_7F4A_7C15`; `next_u64` führt `x ^= x >> 12; x ^= x << 25; x ^= x >> 27; x.wrapping_mul(0x2545_F491_4F6C_DD1D)` aus und speichert den Zustand; `next_f32` liefert `(next_u64() >> 40) as f32 / 16_777_216.0`; `range_f32(lo, hi)` liefert `lo`, wenn `hi <= lo`, sonst `lo + (hi - lo) * next_f32()`; `range_usize(0)` liefert 0, sonst `(next_u64() % upper as u64) as usize`.

- [ ] **Step 6: Tests und Build laufen lassen**

Run: `cargo test && cargo build`
Expected: beide erfolgreich (PASS). Falls der Build wider Erwarten X11-/GL-Header verlangt, stoppen und melden; nicht per `sudo` installieren.

- [ ] **Step 7: Commit**

```bash
git add Cargo.toml Cargo.lock .gitignore src/main.rs src/game.rs
git commit -m "chore: scaffold Cargo project with Vec2 and Rng"
```

---

### Task 2: Spielzustand, Kanone und Zeitklemme

**Files:**
- Modify: `src/game.rs`

**Interfaces:**
- Consumes: `Vec2`, `Rng` aus Task 1.
- Produces:
  - Konstanten: `VIEW_W = 960.0`, `VIEW_H = 720.0`, `GROUND_Y = 660.0`, `CANNON_PIVOT = Vec2::new(480.0, 648.0)`, `BARREL_LEN = 54.0`, `AIM_LIMIT = 1.3962634`, `ROT_SPEED = 2.6179939`, `DT_MAX = 0.05`.
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Mode { Playing, GameOver }`.
  - `#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)] pub struct InputState { pub rotate_left: bool, pub rotate_right: bool, pub fire: bool }`.
  - `#[derive(Debug)] pub struct Game { pub mode: Mode, pub aim: f32, pub rng: Rng }` (spätere Tasks ergänzen Felder).
  - `pub fn clamp_dt(dt: f32) -> f32`.
  - `impl Game`: `pub fn new(seed: u64) -> Self`, `pub fn update(&mut self, dt: f32, input: InputState)`, `pub fn aim_dir(&self) -> Vec2`, `pub fn muzzle_pos(&self) -> Vec2`.
  - Verhalten: `Game::new` → `Playing`, `aim = 0.0`, `rng = Rng::new(seed)`. `update`: nur wenn `Playing`; Links dreht negativ, Rechts positiv um `ROT_SPEED * dt`; beide oder keine → keine Änderung; danach auf `[-AIM_LIMIT, AIM_LIMIT]` klemmen. `aim_dir = Vec2::new(aim.sin(), -aim.cos())`. `muzzle_pos = CANNON_PIVOT + aim_dir() * (BARREL_LEN + 4.0)`. `clamp_dt`: nicht-endlich oder ≤ 0 → 0.0, sonst `dt.min(DT_MAX)`.

- [ ] **Step 1: Fehlschlagende Tests für Kanone und Zeitklemme schreiben**

In `src/game.rs` an `mod tests` anhängen:

```rust
    #[test]
    fn new_game_starts_playing_aiming_up() {
        let g = Game::new(1);
        assert_eq!(g.mode, Mode::Playing);
        assert_eq!(g.aim, 0.0);
        assert_eq!(g.aim_dir(), Vec2::new(0.0, -1.0));
    }

    #[test]
    fn aim_rotates_and_clamps() {
        let right = InputState { rotate_right: true, ..Default::default() };
        let left = InputState { rotate_left: true, ..Default::default() };
        let mut g = Game::new(1);
        g.update(0.1, right);
        assert!((g.aim - ROT_SPEED * 0.1).abs() < 1e-5);
        let before = g.aim;
        g.update(0.0, right);
        assert_eq!(g.aim, before);
        g.update(0.1, InputState { rotate_left: true, rotate_right: true, ..Default::default() });
        assert_eq!(g.aim, before);
        g.update(1.0, right);
        assert_eq!(g.aim, AIM_LIMIT);
        let mut g = Game::new(1);
        g.update(1.0, left);
        assert_eq!(g.aim, -AIM_LIMIT);
    }

    #[test]
    fn aim_dir_is_unit_and_muzzle_on_barrel() {
        let mut g = Game::new(1);
        g.aim = -std::f32::consts::FRAC_PI_4;
        let d = g.aim_dir();
        assert!(d.x < 0.0 && d.y < 0.0);
        g.aim = std::f32::consts::FRAC_PI_4;
        let d = g.aim_dir();
        assert!((d.x - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((d.y + std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((d.length() - 1.0).abs() < 1e-5);
        let dist = g.muzzle_pos().dist_sq(CANNON_PIVOT).sqrt();
        assert!((dist - (BARREL_LEN + 4.0)).abs() < 1e-3);
        let expected = CANNON_PIVOT + d * (BARREL_LEN + 4.0);
        assert!((g.muzzle_pos() - expected).length() < 1e-3);
    }

    #[test]
    fn clamp_dt_handles_hitches_and_bad_values() {
        assert_eq!(clamp_dt(0.016), 0.016);
        assert_eq!(clamp_dt(5.0), DT_MAX);
        assert_eq!(clamp_dt(0.0), 0.0);
        assert_eq!(clamp_dt(-1.0), 0.0);
        assert_eq!(clamp_dt(f32::NAN), 0.0);
    }
```

- [ ] **Step 2: Tests laufen lassen und Fehlschlag bestätigen**

Run: `cargo test`
Expected: Kompilierfehler (`Game`, `Mode`, `InputState`, `clamp_dt` fehlen).

- [ ] **Step 3: Zustand, Konstanten und Kanonenlogik implementieren**

`Game::new` initialisiert nur die oben genannten Felder. `update(dt, input)` prüft `self.mode == Mode::Playing` und rotiert `aim` gemäß Links/Rechts; `aim_dir` und `muzzle_pos` nach den Formeln; `clamp_dt` wie beschrieben.

- [ ] **Step 4: Tests laufen lassen**

Run: `cargo test`
Expected: PASS (alle bisherigen Tests).

- [ ] **Step 5: Commit**

```bash
git add src/game.rs
git commit -m "feat: add game state and rotating cannon logic"
```

---

### Task 3: Feuern, Geschosse und Mündungsblitz

**Files:**
- Modify: `src/game.rs`

**Interfaces:**
- Consumes: Task 2 (`Game`, `Vec2`, `InputState`, `Mode`, `aim_dir`, `muzzle_pos`, `CANNON_PIVOT`, `VIEW_W`, `VIEW_H`).
- Produces:
  - Konstanten: `FIRE_COOLDOWN = 0.18`, `BULLET_SPEED = 700.0`, `BULLET_RADIUS = 5.0`, `OFFSCREEN_MARGIN = 20.0`, `MUZZLE_FLASH_TIME = 0.06`.
  - `#[derive(Debug, Clone, Copy, PartialEq)] pub struct Bullet { pub pos: Vec2, pub vel: Vec2 }`.
  - `Game`-Felder zusätzlich: `pub cooldown: f32`, `pub muzzle_flash: f32`, `pub bullets: Vec<Bullet>`; `Game::new` initialisiert `0.0`, `0.0`, leer.
  - Update-Reihenfolge (spätere Tasks erweitern): `muzzle_flash` um `dt` verringern (min 0); wenn nicht `Playing`, return; sonst Kanone drehen, feuern, Geschosse bewegen/entfernen.
  - Feuern: `cooldown = (cooldown - dt).max(0.0)`; wenn `input.fire && cooldown == 0.0`: Geschoss am `muzzle_pos()` mit `vel = aim_dir() * BULLET_SPEED` anlegen, `cooldown = FIRE_COOLDOWN`, `muzzle_flash = MUZZLE_FLASH_TIME`. Danach werden alle Geschosse um `vel * dt` bewegt und verlassen das Spiel, sobald sie außerhalb von `[-OFFSCREEN_MARGIN, VIEW_W + OFFSCREEN_MARGIN] × [-OFFSCREEN_MARGIN, VIEW_H + OFFSCREEN_MARGIN]` liegen.

- [ ] **Step 1: Fehlschlagende Tests schreiben**

In `mod tests` anhängen:

```rust
    #[test]
    fn fire_spawns_bullet_at_muzzle_when_playing() {
        let mut g = Game::new(1);
        g.update(0.01, InputState { fire: true, ..Default::default() });
        assert_eq!(g.bullets.len(), 1);
        let moved = g.bullets[0].pos.dist_sq(g.muzzle_pos()).sqrt();
        assert!((moved - BULLET_SPEED * 0.01).abs() < 1e-2);
        let vel = g.bullets[0].vel;
        assert!((vel.length() - BULLET_SPEED).abs() < 1e-3);
        assert!(vel.x.abs() < 1e-5 && vel.y < 0.0);
        assert!((g.muzzle_flash - MUZZLE_FLASH_TIME).abs() < 1e-6);
    }

    #[test]
    fn no_fire_without_space_and_no_fire_in_game_over() {
        let mut g = Game::new(1);
        g.update(0.1, InputState::default());
        assert!(g.bullets.is_empty());
        g.mode = Mode::GameOver;
        g.aim = 0.2;
        g.update(0.1, InputState { rotate_right: true, fire: true, ..Default::default() });
        assert!(g.bullets.is_empty());
        assert_eq!(g.aim, 0.2);
    }

    #[test]
    fn holding_fire_uses_cooldown_not_one_bullet_per_frame() {
        let mut g = Game::new(1);
        for _ in 0..6 {
            g.update(0.1, InputState { fire: true, ..Default::default() });
        }
        assert_eq!(g.bullets.len(), 3); // Schüsse in Frame 1, 3 und 5
    }

    #[test]
    fn bullet_moves_and_despawns_offscreen() {
        let mut g = Game::new(1);
        g.update(0.01, InputState { fire: true, ..Default::default() });
        let before = g.bullets[0].pos;
        let vel = g.bullets[0].vel;
        g.update(0.1, InputState::default());
        assert_eq!(g.bullets.len(), 1);
        assert!((g.bullets[0].pos - (before + vel * 0.1)).length() < 1e-3);

        let mut g = Game::new(1);
        g.bullets.push(Bullet { pos: Vec2::new(VIEW_W + 19.0, 100.0), vel: Vec2::new(100.0, 0.0) });
        g.bullets.push(Bullet { pos: Vec2::new(480.0, -19.0), vel: Vec2::new(0.0, -100.0) });
        g.update(0.1, InputState::default());
        assert!(g.bullets.is_empty());
    }

    #[test]
    fn muzzle_flash_decays() {
        let mut g = Game::new(1);
        g.update(0.01, InputState { fire: true, ..Default::default() });
        assert!((g.muzzle_flash - MUZZLE_FLASH_TIME).abs() < 1e-6);
        g.update(0.03, InputState::default());
        assert!((g.muzzle_flash - (MUZZLE_FLASH_TIME - 0.03)).abs() < 1e-6);
        g.update(0.1, InputState::default());
        assert_eq!(g.muzzle_flash, 0.0);
    }
```

- [ ] **Step 2: Tests laufen lassen und Fehlschlag bestätigen**

Run: `cargo test`
Expected: Kompilierfehler (`Bullet`, `cooldown`, `bullets`, `muzzle_flash` fehlen).

- [ ] **Step 3: Feuern, Geschossbewegung und Mündungsblitz implementieren**

`Bullet` und die neuen `Game`-Felder anlegen; die in den Interfaces beschriebene Update-Reihenfolge und Retain-Grenzen umsetzen. `muzzle_flash` wird am Update-Beginn um `dt` verringert; wenn im selben Frame gefeuert wird, setzt das Feuern es wieder auf `MUZZLE_FLASH_TIME`.

- [ ] **Step 4: Tests laufen lassen**

Run: `cargo test`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/game.rs
git commit -m "feat: add cannon firing, bullets and muzzle flash"
```

---

### Task 4: Flugzeuge, Spawner und Schwierigkeit

**Files:**
- Modify: `src/game.rs`

**Interfaces:**
- Consumes: Task 1–3 (`Rng`, `Vec2`, `Game`, `InputState`, `Mode`).
- Produces:
  - Konstanten: `PLANE_HIT_RADIUS = 20.0`, `PLANE_HALF_H = 22.0`, `PLANE_SPAWN_X_MIN = 40.0`, `PLANE_SPAWN_X_MAX = 920.0`, `SPAWN_INTERVAL_START = 1.3`, `SPAWN_INTERVAL_MIN = 0.5`, `SPAWN_RAMP_SECS = 45.0`, `FALL_SPEED_BASE = 110.0`, `FALL_SPEED_RAMP = 2.5`, `FALL_SPEED_JITTER = 15.0`, `FALL_SPEED_MIN = 90.0`, `FALL_SPEED_MAX = 280.0`.
  - `#[derive(Debug, Clone, Copy, PartialEq)] pub struct Plane { pub pos: Vec2, pub speed: f32 }`.
  - `pub fn spawn_interval(elapsed: f32) -> f32` = `(1.3 - 0.8 * (elapsed / 45.0)).clamp(0.5, 1.3)`.
  - `pub fn fall_speed(elapsed: f32, jitter: f32) -> f32` = `(110.0 + 2.5 * elapsed + jitter).clamp(90.0, 280.0)`.
  - `Game`-Felder zusätzlich: `pub elapsed: f32`, `pub spawn_timer: f32`, `pub planes: Vec<Plane>`; `Game::new` initialisiert `0.0`, `0.0`, leer.
  - Update-Reihenfolge in `Playing`: `elapsed += dt`; Kanone; Feuern; Spawner; Geschosse; Flugzeuge. Der Spawner: `spawn_timer -= dt`; solange `spawn_timer <= 0.0`: `x = rng.range_f32(40.0, 920.0)`, `jitter = rng.range_f32(-15.0, 15.0)`, `speed = fall_speed(elapsed, jitter)`, `Plane { pos: Vec2::new(x, -PLANE_HALF_H), speed }` pushen, `spawn_timer += spawn_interval(elapsed)`. Flugzeuge bewegen sich nur mit `pos.y += speed * dt`; `x` bleibt unverändert.

- [ ] **Step 1: Fehlschlagende Tests schreiben**

In `mod tests` anhängen:

```rust
    #[test]
    fn spawn_interval_and_fall_speed_follow_spec() {
        assert!((spawn_interval(0.0) - 1.3).abs() < 1e-5);
        assert!((spawn_interval(22.5) - 0.9).abs() < 1e-4);
        assert!((spawn_interval(45.0) - 0.5).abs() < 1e-4);
        assert_eq!(spawn_interval(500.0), 0.5);
        let mut prev = spawn_interval(0.0);
        for i in 1..=60 {
            let cur = spawn_interval(i as f32);
            assert!(cur <= prev && cur >= 0.5);
            prev = cur;
        }
        assert!((fall_speed(0.0, 0.0) - 110.0).abs() < 1e-5);
        assert!((fall_speed(10.0, 0.0) - 135.0).abs() < 1e-5);
        assert_eq!(fall_speed(100.0, 0.0), 280.0);
        assert_eq!(fall_speed(0.0, -100.0), 90.0);
        assert_eq!(fall_speed(0.0, 250.0), 280.0);
    }

    #[test]
    fn first_plane_spawns_and_falls_straight_down() {
        let mut g = Game::new(1);
        assert!(g.planes.is_empty());
        g.update(0.01, InputState::default());
        assert_eq!(g.planes.len(), 1);
        let p = g.planes[0];
        assert!((PLANE_SPAWN_X_MIN..=PLANE_SPAWN_X_MAX).contains(&p.pos.x));
        assert!((FALL_SPEED_MIN..=FALL_SPEED_MAX).contains(&p.speed));
        assert!(p.pos.y < 0.0);
        g.update(0.1, InputState::default());
        assert_eq!(g.planes.len(), 1);
        assert_eq!(g.planes[0].pos.x, p.pos.x);
        assert!((g.planes[0].pos.y - (p.pos.y + p.speed * 0.1)).abs() < 1e-3);
    }

    #[test]
    fn spawner_produces_bounded_planes_over_three_seconds() {
        let mut g = Game::new(7);
        for _ in 0..60 {
            g.update(0.05, InputState::default());
        }
        assert!(g.planes.len() >= 2);
        for p in &g.planes {
            assert!((PLANE_SPAWN_X_MIN..=PLANE_SPAWN_X_MAX).contains(&p.pos.x));
            assert!((FALL_SPEED_MIN..=FALL_SPEED_MAX).contains(&p.speed));
        }
    }
```

- [ ] **Step 2: Tests laufen lassen und Fehlschlag bestätigen**

Run: `cargo test`
Expected: Kompilierfehler (`Plane`, `spawn_interval`, `fall_speed`, `planes`, `elapsed`, `spawn_timer` fehlen).

- [ ] **Step 3: Spawner, Fallbewegung und Schwierigkeitshelfer implementieren**

`Plane`, `spawn_interval`, `fall_speed` und die neuen `Game`-Felder anlegen; die Update-Reihenfolge wie in den Interfaces beschrieben erweitern. Der erste Spawn erfolgt wegen `spawn_timer = 0.0` beim ersten Update.

- [ ] **Step 4: Tests laufen lassen**

Run: `cargo test`
Expected: PASS (alle bisherigen Tests).

- [ ] **Step 5: Commit**

```bash
git add src/game.rs
git commit -m "feat: spawn falling enemy planes with rising difficulty"
```

---

### Task 5: Landung, Game Over, Einfrieren und Neustart

**Files:**
- Modify: `src/game.rs`

**Interfaces:**
- Consumes: Task 2–4 (`Game`, `Mode`, `Plane`, `Bullet`, `GROUND_Y`, `PLANE_HALF_H`).
- Produces:
  - Konstanten: `LANDINGS_TO_END = 3`, `LANDING_FLASH_TIME = 0.35`.
  - `Game`-Felder zusätzlich: `pub landed: u32` und `pub landing_flash: f32` (`Game::new`: `0`, `0.0`).
  - `impl Game`: `pub fn restart(&mut self, seed: u64)` = `*self = Game::new(seed)`; privat `fn handle_landings(&mut self)`.
  - Update: `landing_flash` am Update-Beginn um `dt` verringern (min 0, auch in `GameOver`); wenn nicht `Playing`, früh zurückkehren (Flugzeuge, Geschosse, Kanone, Spawner, Timer `elapsed`/`cooldown` bleiben eingefroren); in `Playing` nach der Flugzeugbewegung `handle_landings()` aufrufen.
  - Landung: Jedes Flugzeug mit `pos.y + PLANE_HALF_H >= GROUND_Y` wird entfernt. Solange `mode == Playing`, gilt `landed = (landed + 1).min(LANDINGS_TO_END)`, `landing_flash = LANDING_FLASH_TIME`; bei `landed >= LANDINGS_TO_END` wird `mode = Mode::GameOver`. Weitere im selben Frame den Boden erreichende Flugzeuge werden verworfen, aber nicht mehr gezählt; Flugzeuge oberhalb des Bodens bleiben erhalten.

- [ ] **Step 1: Fehlschlagende Tests schreiben**

In `mod tests` anhängen:

```rust
    #[test]
    fn plane_lands_at_ground_removed_and_counted() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.planes.push(Plane { pos: Vec2::new(300.0, GROUND_Y - PLANE_HALF_H - 0.5), speed: 100.0 });
        g.update(0.02, InputState::default());
        assert!(g.planes.is_empty());
        assert_eq!(g.landed, 1);
        assert_eq!(g.landing_flash, LANDING_FLASH_TIME);
        assert_eq!(g.mode, Mode::Playing);
    }

    #[test]
    fn plane_above_ground_keeps_falling() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.planes.push(Plane { pos: Vec2::new(300.0, 100.0), speed: 50.0 });
        g.update(0.05, InputState::default());
        assert_eq!(g.planes.len(), 1);
        assert_eq!(g.landed, 0);
        assert!((g.planes[0].pos.y - 102.5).abs() < 1e-4);
    }

    #[test]
    fn third_landing_ends_game() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        for expected in 1..=3 {
            g.planes.push(Plane { pos: Vec2::new(300.0, GROUND_Y - PLANE_HALF_H - 0.5), speed: 100.0 });
            g.update(0.02, InputState::default());
            assert_eq!(g.landed, expected);
            assert_eq!(g.mode, if expected < 3 { Mode::Playing } else { Mode::GameOver });
        }
    }

    #[test]
    fn multiple_landings_same_frame_never_exceed_three() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.landed = 2;
        g.planes.push(Plane { pos: Vec2::new(200.0, GROUND_Y - PLANE_HALF_H - 0.5), speed: 100.0 });
        g.planes.push(Plane { pos: Vec2::new(500.0, GROUND_Y - PLANE_HALF_H - 0.5), speed: 100.0 });
        g.update(0.02, InputState::default());
        assert_eq!(g.landed, 3);
        assert_eq!(g.mode, Mode::GameOver);
        assert_eq!(g.landing_flash, LANDING_FLASH_TIME);
    }

    #[test]
    fn game_over_freezes_world_and_ignores_input() {
        let mut g = Game::new(1);
        g.mode = Mode::GameOver;
        g.aim = 0.0;
        g.elapsed = 1.0;
        g.spawn_timer = 0.5;
        g.cooldown = 0.1;
        g.landing_flash = LANDING_FLASH_TIME;
        g.planes.push(Plane { pos: Vec2::new(300.0, 100.0), speed: 100.0 });
        g.bullets.push(Bullet { pos: Vec2::new(400.0, 200.0), vel: Vec2::new(0.0, -700.0) });
        g.update(0.1, InputState { rotate_right: true, fire: true, ..Default::default() });
        assert_eq!(g.aim, 0.0);
        assert_eq!(g.elapsed, 1.0);
        assert_eq!(g.spawn_timer, 0.5);
        assert_eq!(g.cooldown, 0.1);
        assert_eq!(g.bullets.len(), 1);
        assert_eq!(g.bullets[0].pos, Vec2::new(400.0, 200.0));
        assert_eq!(g.planes[0].pos, Vec2::new(300.0, 100.0));
        assert!((g.landing_flash - (LANDING_FLASH_TIME - 0.1)).abs() < 1e-6);
    }

    #[test]
    fn restart_clears_state_and_resumes() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.update(0.1, InputState { rotate_right: true, fire: true, ..Default::default() });
        g.landed = 3;
        g.mode = Mode::GameOver;
        g.landing_flash = 0.3;
        g.restart(2);
        assert_eq!(g.mode, Mode::Playing);
        assert_eq!(g.aim, 0.0);
        assert_eq!(g.landed, 0);
        assert_eq!(g.cooldown, 0.0);
        assert_eq!(g.muzzle_flash, 0.0);
        assert_eq!(g.elapsed, 0.0);
        assert_eq!(g.spawn_timer, 0.0);
        assert_eq!(g.landing_flash, 0.0);
        assert!(g.bullets.is_empty());
        assert!(g.planes.is_empty());
        let mut other = Game::new(1);
        assert_ne!(g.rng.next_u64(), other.rng.next_u64());
    }
```

- [ ] **Step 2: Tests laufen lassen und Fehlschlag bestätigen**

Run: `cargo test`
Expected: Kompilierfehler (`landed`, `landing_flash`, `restart` fehlen).

- [ ] **Step 3: `landed`, `landing_flash`, `handle_landings` und `restart` implementieren**

`Game::new` um `landed: 0`, `landing_flash: 0.0` ergänzen; `landing_flash` am Update-Beginn altern lassen; in `Playing` `handle_landings()` nach der Flugzeugbewegung ausführen; `restart` setzt den Zustand auf `Game::new(seed)`. Die Update-Reihenfolge der vorherigen Tasks bleibt erhalten.

- [ ] **Step 4: Tests laufen lassen**

Run: `cargo test`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/game.rs
git commit -m "feat: count plane landings and end game after three"
```

---

### Task 6: Kollisionen, Explosionen und Partikel

**Files:**
- Modify: `src/game.rs`

**Interfaces:**
- Consumes: Task 1–5 (`Rng`, `Vec2`, `Game`, `Plane`, `Bullet`, `Mode`, `GROUND_Y`, `BULLET_RADIUS`, `PLANE_HIT_RADIUS`, `PLANE_HALF_H`, `LANDINGS_TO_END`).
- Produces:
  - Konstanten: `HIT_SCORE = 10`, `EXPLOSION_PARTICLES = 20`, `PARTICLE_SPEED_MIN = 60.0`, `PARTICLE_SPEED_MAX = 280.0`, `PARTICLE_LIFE_MIN = 0.35`, `PARTICLE_LIFE_MAX = 0.75`, `PARTICLE_RADIUS_MIN = 2.0`, `PARTICLE_RADIUS_MAX = 5.0`, `PARTICLE_COLORS: [[f32; 3]; 3] = [[1.0, 0.8470588, 0.4], [1.0, 0.6235294, 0.2627451], [1.0, 0.3019608, 0.3019608]]`.
  - `#[derive(Debug, Clone, Copy, PartialEq)] pub struct Particle { pub pos: Vec2, pub vel: Vec2, pub age: f32, pub lifetime: f32, pub radius: f32, pub color: [f32; 3] }` mit `pub fn alpha(&self) -> f32` = `(1.0 - self.age / self.lifetime).clamp(0.0, 1.0)`.
  - `Game`-Feld zusätzlich: `pub particles: Vec<Particle>` (`Game::new`: leer); privat `fn spawn_explosion(&mut self, pos: Vec2)`, `fn handle_collisions(&mut self)`, `fn update_particles(&mut self, dt: f32)`.
  - Update-Reihenfolge (vollständig): Timer (`muzzle_flash`, `landing_flash`) altern; `update_particles(dt)`; wenn nicht `Playing`, return; `elapsed += dt`; Kanone; Feuern; Spawner; Geschosse bewegen; Flugzeuge bewegen; `handle_collisions()`; `handle_landings()`.
  - Kollision: Für jedes Geschoss in Reihenfolge das erste noch nicht getroffene Flugzeug in Reihenfolge suchen, bei `dist_sq <= (BULLET_RADIUS + PLANE_HIT_RADIUS)^2` (= 25²) markieren; danach getroffene Geschosse und Flugzeuge entfernen, pro getroffenem Flugzeug `score += 10` und eine Explosion erzeugen. Ein Flugzeug wird pro Frame höchstens einmal getroffen; ein zweites Geschoss auf dasselbe Flugzeug bleibt erhalten. Kollisionen laufen vor `handle_landings`.
  - Explosion: 20 Partikel am Flugzeugmittelpunkt; je Partikel Winkel in `[0, TAU)`, Tempo in `[60, 280]`, Lebensdauer in `[0.35, 0.75]`, Radius in `[2, 5]`, Farbe zufällig aus `PARTICLE_COLORS`; Startgeschwindigkeit `(cos, sin) * Tempo`, `age = 0.0`.
  - Partikel-Update: `age += dt`, `pos += vel * dt`; entfernen, sobald `age >= lifetime`; läuft auch in `GameOver`.

- [ ] **Step 1: Fehlschlagende Tests schreiben**

In `mod tests` anhängen:

```rust
    #[test]
    fn bullet_hits_plane_scores_and_spawns_particles() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.planes.push(Plane { pos: Vec2::new(500.0, 300.0), speed: 0.0 });
        g.bullets.push(Bullet { pos: Vec2::new(500.0, 300.0), vel: Vec2::new(0.0, 0.0) });
        g.update(0.01, InputState::default());
        assert!(g.planes.is_empty());
        assert!(g.bullets.is_empty());
        assert_eq!(g.score, HIT_SCORE);
        assert_eq!(g.particles.len(), EXPLOSION_PARTICLES);
        for p in &g.particles {
            assert_eq!(p.age, 0.0);
            assert!((PARTICLE_LIFE_MIN..=PARTICLE_LIFE_MAX).contains(&p.lifetime));
            assert!((PARTICLE_RADIUS_MIN..=PARTICLE_RADIUS_MAX).contains(&p.radius));
            let speed = p.vel.length();
            assert!((PARTICLE_SPEED_MIN - 1e-3..=PARTICLE_SPEED_MAX + 1e-3).contains(&speed));
            assert!(PARTICLE_COLORS.contains(&p.color));
        }
        assert!((g.particles[0].alpha() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn non_overlapping_bullet_misses() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.planes.push(Plane { pos: Vec2::new(500.0, 300.0), speed: 0.0 });
        g.bullets.push(Bullet { pos: Vec2::new(500.0, 340.0), vel: Vec2::new(0.0, 0.0) });
        g.update(0.01, InputState::default());
        assert_eq!(g.score, 0);
        assert_eq!(g.planes.len(), 1);
        assert_eq!(g.bullets.len(), 1);
        assert!(g.particles.is_empty());
    }

    #[test]
    fn one_plane_only_scores_once_with_two_bullets() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.planes.push(Plane { pos: Vec2::new(500.0, 300.0), speed: 0.0 });
        g.bullets.push(Bullet { pos: Vec2::new(500.0, 300.0), vel: Vec2::new(0.0, 0.0) });
        g.bullets.push(Bullet { pos: Vec2::new(500.0, 300.0), vel: Vec2::new(0.0, 0.0) });
        g.update(0.01, InputState::default());
        assert_eq!(g.score, HIT_SCORE);
        assert!(g.planes.is_empty());
        assert_eq!(g.particles.len(), EXPLOSION_PARTICLES);
        assert_eq!(g.bullets.len(), 1);
    }

    #[test]
    fn hit_takes_priority_over_landing_in_same_frame() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.planes.push(Plane { pos: Vec2::new(500.0, GROUND_Y - PLANE_HALF_H), speed: 0.0 });
        g.bullets.push(Bullet { pos: Vec2::new(500.0, GROUND_Y - PLANE_HALF_H), vel: Vec2::new(0.0, 0.0) });
        g.update(0.01, InputState::default());
        assert_eq!(g.score, HIT_SCORE);
        assert_eq!(g.landed, 0);
        assert_eq!(g.mode, Mode::Playing);
        assert!(g.planes.is_empty());
        assert_eq!(g.particles.len(), EXPLOSION_PARTICLES);
    }

    #[test]
    fn hit_detected_at_max_frame_step() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.planes.push(Plane { pos: Vec2::new(500.0, 300.0), speed: 0.0 });
        g.bullets.push(Bullet { pos: Vec2::new(500.0, 358.0), vel: Vec2::new(0.0, -BULLET_SPEED) });
        g.update(DT_MAX, InputState::default());
        assert_eq!(g.score, HIT_SCORE);
        assert!(g.planes.is_empty());
        assert!(g.bullets.is_empty());
    }

    #[test]
    fn particles_age_move_and_expire() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.particles.push(Particle {
            pos: Vec2::new(100.0, 100.0),
            vel: Vec2::new(100.0, 0.0),
            age: 0.0,
            lifetime: 0.5,
            radius: 3.0,
            color: PARTICLE_COLORS[0],
        });
        g.update(0.2, InputState::default());
        assert_eq!(g.particles.len(), 1);
        assert!((g.particles[0].age - 0.2).abs() < 1e-6);
        assert!((g.particles[0].pos.x - 120.0).abs() < 1e-3);
        assert!((g.particles[0].alpha() - 0.6).abs() < 1e-5);
        g.update(0.4, InputState::default());
        assert!(g.particles.is_empty());
        let old = Particle {
            pos: Vec2::new(0.0, 0.0),
            vel: Vec2::new(0.0, 0.0),
            age: 2.0,
            lifetime: 1.0,
            radius: 2.0,
            color: PARTICLE_COLORS[0],
        };
        assert_eq!(old.alpha(), 0.0);
    }

    #[test]
    fn particles_keep_fading_in_game_over() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.mode = Mode::GameOver;
        g.particles.push(Particle {
            pos: Vec2::new(100.0, 100.0),
            vel: Vec2::new(50.0, 0.0),
            age: 0.0,
            lifetime: 1.0,
            radius: 3.0,
            color: PARTICLE_COLORS[0],
        });
        g.update(0.1, InputState::default());
        assert_eq!(g.particles.len(), 1);
        assert!((g.particles[0].age - 0.1).abs() < 1e-6);
        assert!((g.particles[0].pos.x - 105.0).abs() < 1e-3);
    }

    #[test]
    fn restart_clears_particles_and_resumes() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.spawn_explosion(Vec2::new(480.0, 300.0));
        g.score = 10;
        g.landed = 3;
        g.mode = Mode::GameOver;
        g.landing_flash = 0.35;
        assert_eq!(g.particles.len(), EXPLOSION_PARTICLES);
        g.restart(99);
        assert_eq!(g.mode, Mode::Playing);
        assert!(g.particles.is_empty());
        assert_eq!(g.score, 0);
        assert_eq!(g.landed, 0);
        assert_eq!(g.landing_flash, 0.0);
        g.update(0.01, InputState::default());
        assert_eq!(g.planes.len(), 1);
    }
```

- [ ] **Step 2: Tests laufen lassen und Fehlschlag bestätigen**

Run: `cargo test`
Expected: Kompilierfehler (`Particle`, `HIT_SCORE`, `score`, `particles`, `spawn_explosion` fehlen).

- [ ] **Step 3: Kollision, Explosion und Partikel implementieren**

`score: u32` (Start 0) und `particles` am `Game` ergänzen; Helfer `spawn_explosion`, `handle_collisions`, `update_particles` privat implementieren. `update` auf die vollständige Reihenfolge erweitern; `update_particles` läuft vor dem `Playing`-Frühausstieg, damit Partikel in `GameOver` weiter ausblenden. Beim Kollidieren zuerst markieren, dann Geschosse/Flugzeuge aufräumen und Explosionen erzeugen (Borrow-Konflikte durch getrennte Markierungsphase vermeiden). Zusätzliche optionale Effekte sind nicht Teil dieses Plans.

- [ ] **Step 4: Tests laufen lassen**

Run: `cargo test`
Expected: PASS (alle Tests aus Task 1–6).

- [ ] **Step 5: Commit**

```bash
git add src/game.rs
git commit -m "feat: add bullet-plane collisions and particle explosions"
```

---

### Task 7: Darstellung

**Files:**
- Create: `src/render.rs`
- Modify: `src/main.rs`

**Interfaces:**
- Consumes: alle öffentlichen Typen/Konstanten/Methoden aus `src/game.rs`: `Game`, `Mode`, `Rng`, `Vec2`, `VIEW_W`, `VIEW_H`, `GROUND_Y`, `CANNON_PIVOT`, `BARREL_LEN`, `BULLET_RADIUS`, `PLANE_HALF_H`, `MUZZLE_FLASH_TIME`, `LANDING_FLASH_TIME`, `Game::aim_dir()`, `Game::muzzle_pos()`, Felder `mode`, `aim`, `muzzle_flash`, `score`, `landed`, `landing_flash`, `bullets` (`.pos`), `planes` (`.pos`), `particles` (`.pos`, `.radius`, `.color`, `.alpha()`).
- Produces: `pub fn draw(game: &Game)` in `src/render.rs`; `main.rs` bekommt `mod render;` und zeigt das Spiel (in dieser Task noch mit `InputState::default()`).

**Sichtprüfung – was auf dem Screenshot zu erkennen sein muss:**
- Fenster `FLUGABWEHR`, 960×720.
- Himmel mit vertikalem Verlauf (dunkles Nachtblau oben → warmes Dämmerungsviolett/Rot am Horizont) und ca. 60 kleinen, deterministischen Sternen (fester Seed, nicht pro Frame neu würfeln).
- Bodenstreifen ab `GROUND_Y` mit heller Horizontlinie.
- Kanone mittig am `CANNON_PIVOT`: grauer Sockel und dicker, heller Lauf mit dunkler Kontur entlang `aim_dir()`; bei `muzzle_flash > 0` ein kurzer gelb-weißer Mündungsblitz am `muzzle_pos()`.
- Flugzeuge in **Frontalansicht**: symmetrische Flügel links und rechts, Rumpf/Nase mittig nach unten, helle Silhouette mit roten Akzenten, dunkle Kontur; keine seitliche Profilzeichnung.
- Geschosse als leuchtende gelbe Kreise mit kleinem Glow; Partikel als gefüllte Kreise mit Farbe `p.color` und Deckkraft `p.alpha()`.
- HUD oben links `PUNKTE: {score}`, oben rechts `LANDUNGEN: {landed}/3` (rechtsbündig mit `measure_text`), helle Schrift mit dunklem Schatten.
- Steuerungshinweis unten mittig: `PFEILTASTEN: DREHEN | LEERTASTE: FEUERN | R: NEUSTART | ESC: BEENDEN` (ASCII, gut lesbar).
- Lande-Blitz: bei `landing_flash > 0` vollflächiges Rot mit Deckkraft `0.35 * (landing_flash / LANDING_FLASH_TIME).clamp(0.0, 1.0)`, nach der Szene und vor dem HUD gezeichnet.
- Game-Over-Overlay bei `Mode::GameOver`: dunkler Schleier (schwarz, 60 % Deckkraft), zentrierter Text `GAME OVER`, `PUNKTE: {score}`, `3 FLUGZEUGE GELANDET`, `R: NEUSTART | ESC: BEENDEN`.

- [ ] **Step 1: `src/render.rs` mit `pub fn draw(game: &Game)` anlegen**

Alle oben genannten Elemente in der Reihenfolge Himmel/Sterne → Boden → Flugzeuge → Geschosse → Kanone → Partikel → Mündungsblitz → Lande-Blitz → HUD → Game-Over-Overlay zeichnen. `clear_background` zuerst. Nur ASCII-Strings verwenden. Farben/Formpunkte innerhalb der Vorgaben selbst wählen; Hilfsfunktionen für Farbverlauf, zentrierten Text und Flugzeug-/Kanonensilhouette dürfen privat sein.

- [ ] **Step 2: `src/main.rs` auf Darstellung umstellen**

`mod render;` ergänzen und den Loop aus Task 1 ersetzen durch:

```rust
let mut game = game::Game::new(1);
loop {
    let dt = game::clamp_dt(get_frame_time());
    game.update(dt, game::InputState::default());
    render::draw(&game);
    next_frame().await;
}
```

- [ ] **Step 3: Build und Tests prüfen**

Run: `cargo test && cargo build`
Expected: PASS, keine Fehler.

- [ ] **Step 4: Echte Fenster-Sichtprüfung (Szene)**

Run:
```bash
DISPLAY=:0 ./target/debug/flugabwehr >/tmp/flugabwehr-task7.log 2>&1 &
PID=$!
sleep 2
WID=$(wmctrl -l | awk '/FLUGABWEHR/{print $1; exit}')
import -window "$WID" /tmp/flugabwehr-scene.png
sleep 11
import -window "$WID" /tmp/flugabwehr-gameover.png
kill "$PID"
```
Die beiden PNGs ansehen (`Read`). Erwartet: Im Szene-Screenshot sind Himmel, Sterne, Boden, Kanone, HUD (`PUNKTE: 0`, `LANDUNGEN: 0/3`), Steuerungshinweis und mindestens ein frontales Flugzeug sichtbar; keine Ersatzzeichen/Kästchen. Im zweiten Screenshot ist das Game-Over-Overlay mit allen Texten sichtbar, weil ohne Eingabe drei Flugzeuge landen. Log auf Panics prüfen. Falls `import -window` mit der WM-ID scheitert, die Fenster-ID über `xwininfo -root -tree | grep FLUGABWEHR` holen; falls das Fenster nicht erscheint, die Ausgabe in `/tmp/flugabwehr-task7.log` diagnostizieren.

- [ ] **Step 5: Commit**

```bash
git add src/render.rs src/main.rs
git commit -m "feat: render the cannon, planes, effects and HUD"
```

---

### Task 8: Hauptschleife, README und End-to-End-Abnahme

**Files:**
- Modify: `src/main.rs`
- Create: `README.md`

**Interfaces:**
- Consumes: `Game::new`, `Game::update`, `Game::restart`, `clamp_dt`, `InputState`, `Mode`, `render::draw`.
- Produces: endgültige Hauptschleife und Anleitung; spielbares Release-Binary.

- [ ] **Step 1: Endgültige Eingabe-/Fensterschleife in `src/main.rs` schreiben**

- `fn initial_seed() -> u64`: Nanosekunden seit `UNIX_EPOCH`, Fallback `0x1234_5678_9ABC_DEF0`.
- `let mut seed = initial_seed(); let mut game = Game::new(seed);`
- Pro Frame:
  1. `if is_key_pressed(KeyCode::Escape) { macroquad::miniquad::window::quit(); return; }`
  2. `if is_key_pressed(KeyCode::R) || is_key_pressed(KeyCode::Enter) { seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15); game.restart(seed); }`
  3. `let input = InputState { rotate_left: is_key_down(KeyCode::Left), rotate_right: is_key_down(KeyCode::Right), fire: is_key_down(KeyCode::Space) };`
  4. `let dt = clamp_dt(get_frame_time()); game.update(dt, input); render::draw(&game); next_frame().await;`
- `window_conf()` bleibt: Titel `FLUGABWEHR`, 960×720, nicht resizable. Falls `quit(); return;` das Fenster im Test nicht schließt, auf `std::process::exit(0)` wechseln und erneut prüfen.

- [ ] **Step 2: `README.md` schreiben**

Deutsch (die ASCII-Regel gilt nur für die Spieloberfläche; im Fließtext sind Umlaute erlaubt), mit Abschnitten: Was ist das; Voraussetzungen (Linux/X11/OpenGL-Runtime, Rust/Cargo, erster Build braucht crates.io); Starten (`cargo run --release`); Steuerung (Pfeiltasten links/rechts, Leertaste, `R`/`Enter`, `Esc`); Regeln (3 Landungen = Game Over, 10 Punkte pro Treffer, Schwierigkeit steigt); Tests (`cargo test`); Projektaufbau; Hinweis, dass es keinen Sound, keine Assets und keine Highscores gibt.

- [ ] **Step 3: Automatische Prüfung**

Run: `cargo test && cargo build --release`
Expected: alle Tests PASS, Release-Build erfolgreich; keine Compiler-Fehler.

- [ ] **Step 4: End-to-End-Prüfung mit echtem Fenster und XTEST**

1. Release-Binary starten:
   ```bash
   DISPLAY=:0 ./target/release/flugabwehr >/tmp/flugabwehr-e2e.log 2>&1 &
   PID=$!
   sleep 1
   WID=$(wmctrl -l | awk '/FLUGABWEHR/{print $1; exit}')
   ```
2. Anfangszustand sichern: `import -window "$WID" /tmp/e2e-start.png`; prüfen, dass HUD `PUNKTE: 0` und `LANDUNGEN: 0/3` zeigt und die Kanone senkrecht steht.
3. Fenster aktivieren (`wmctrl -a FLUGABWEHR` oder Fokus per `python-xlib`) und Tasteneingaben per XTEST senden. Temporären Helfer `/tmp/flug_x11.py` nutzen, der `Xlib.ext.xtest.fake_input` mit `X.KeyPress`/`X.KeyRelease` für `XK.XK_Right`, `XK.XK_Left`, `XK.XK_space`, `XK.XK_r`, `XK.XK_Escape` sendet und `display.sync()` aufruft; nicht committen.
   - Rechts-Pfeil ca. 0,5 s halten → Foto `/tmp/e2e-right.png`: der Lauf ist nach rechts gedreht.
   - Leertaste ca. 0,5 s halten → Foto `/tmp/e2e-fire.png`: Geschosse/Mündungsblitz sichtbar.
   - Leertaste gedrückt halten und die Kanone einige Sekunden lang langsam nach links/rechts schwenken, bis ein Flugzeug getroffen wird → Fotos `/tmp/e2e-hit.png` bzw. `/tmp/e2e-score.png`: Explosion sichtbar und/oder `PUNKTE` > 0. Falls nach ~15 s kein Treffer: erneut versuchen; die Treffer-/Kollisionslogik ist zusätzlich durch die Unit-Tests abgedeckt.
   - Alle Tasten loslassen und ohne Eingabe warten, bis drei Flugzeuge landen → Foto `/tmp/e2e-gameover.png`: Overlay `GAME OVER`, `3 FLUGZEUGE GELANDET`, `R: NEUSTART | ESC: BEENDEN`.
   - `r` senden → Foto `/tmp/e2e-restart.png`: neues Spiel, `PUNKTE: 0`, `LANDUNGEN: 0/3`, Game-Over-Overlay weg, erstes Flugzeug erscheint.
   - `Escape` senden; prüfen, dass der Prozess endet (`kill -0 "$PID"` muss fehlschlagen); Log auf Panics prüfen.
4. Falls XTEST im konkreten Aufbau keine Eingaben zustellt, dies im Abschlussbericht offenlegen; dann Darstellung/Game-Over-Ablauf per Screenshot prüfen und die Eingabe- sowie Trefferpfade über die Unit-Tests abdecken, statt Erfolg zu behaupten.

- [ ] **Step 5: Abschluss-Commit**

```bash
git add src/main.rs README.md
git commit -m "feat: wire up controls, restart and document the game"
```

- [ ] **Step 6: Abschlussprüfung**

Run: `cargo test && cargo build --release && git status --short`
Expected: Tests PASS, Release-Build erfolgreich, Arbeitsbaum sauber (bis auf nicht versionierte Screenshots in `/tmp`).
