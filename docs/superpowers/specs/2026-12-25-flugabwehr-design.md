# Flugabwehr – Design-Dokument

- **Datum:** 2026-12-25
- **Status:** Entwurf zur Abnahme
- **Projektort:** `/home/dima/Testumgebung`
- **Stack:** Rust 1.96, Macroquad 0.4, Linux/X11

## Absicht und Warum

Ein kleines, sofort spielbares 2D-Arcade-Spiel für den Linux-Desktop, komplett in
Rust und direkt im leeren Ordner `~/Testumgebung`. Feindliche Flugzeuge fallen
von oben herab und wollen landen. Unten steht eine Kanone, die man mit den
Pfeiltasten dreht und mit der Leertaste abfeuert. Ein Treffer lässt das Flugzeug
explodieren. Sobald drei Flugzeuge gelandet sind, ist das Spiel zu Ende.

Der Zweck ist ein kleines Spiel für zwischendurch: starten, zielen, schießen,
Spaß haben. Es ist kein Produkt, keine Engine-Demo und kein umfangreiches
Spielprojekt. Diese Zweckbestimmung ist die Lesart des Entwurfs; der
Auftraggeber hat sie nicht widersprochen.

## Ziele

- Startet und läuft unter Linux/X11 mit der vorhandenen Rust-Toolchain, ohne
  `sudo`, ohne System-Entwicklungspakete und ohne Netzwerk zur Laufzeit.
- Sofort spielbar: Start direkt ins Spielgeschehen, keine Menüs, keine
  Tutorials, keine externen Assets, kein Sound.
- Der beschriebene Kernspaß funktioniert vollständig: Flugzeuge fallen von oben
  nach unten, die Kanone lässt sich mit den Pfeiltasten drehen, die Leertaste
  feuert, Treffer explodieren Flugzeuge, und nach drei Landungen endet das Spiel.
- Explosionen und Treffer sind deutlich sichtbar und fühlen sich knackig an.
- Die Spiellogik ist frei von Makroquad-Abhängigkeiten und deterministisch mit
  Unit-Tests prüfbar; das Spiel lässt sich zusätzlich als echtes Fenster starten
  und per Screenshot/Tastatureingabe verifizieren.
- Kleiner, gut verständlicher Code mit klarer Trennung von Logik und
  Darstellung; `cargo test` und `cargo build --release` laufen sauber durch.

## Nicht-Ziele

- Kein Sound und keine Musik.
- Keine Highscore-Persistenz über Programmstarts hinweg, keine Speicherstände.
- Keine Startbildschirme, Level/Kampagnen oder Pausenmenüs.
- Keine Maus-, Gamepad- oder Touchsteuerung, kein Resize, kein Vollbild.
- Keine weiteren Plattformen (nur Linux/X11), keine Netzwerk- oder
  Mehrspielerfunktionen.
- Keine externen Grafikdateien, Schriften oder Asset-Pakete.
- Keine Internationalisierung; die Oberfläche ist deutsch und benutzt nur
  ASCII-Zeichen (wegen der eingebauten Standardschrift).
- Keine Physik-Engine, keine Kollisionsbibliothek, kein ECS.

## Anti-Ziele

Ein Ergebnis gilt als Fehlschlag, wenn:

- das Spiel `sudo`, fehlende X11-/GL-Entwicklerheader oder eine
  Netzwerkverbindung zur Laufzeit braucht;
- zufälliges Verhalten ohne Seed nicht reproduzierbar wäre oder Tests von einem
  Display abhingen;
- Flugzeuge landen könnten, ohne gezählt zu werden, oder das Spiel bei weniger
  oder mehr als drei Landungen enden würde;
- Treffer nicht explodieren oder nicht als Treffer zählen;
- das Spiel nach Game Over weiterläuft (Bewegung, Schießen, Punkte) oder nicht
  sauber neu gestartet werden kann;
- der Umfang in Richtung Spiel-Engine, Menüsystem, Assets oder Audio entgleist.

## Vom Auftraggeber entschieden

- Sprache: Rust.
- Zielsystem: Linux, Projekt im Ordner `/home/dima/Testumgebung`.
- Feindliche Flugzeuge fallen von oben nach unten und versuchen zu landen.
  Man sieht sie von vorne (Frontalansicht); sie fallen rein senkrecht von oben
  nach unten und bewegen sich nicht von links nach rechts.
- Unten am Boden steht eine Kanone, die man mit den Cursor-/Pfeiltasten dreht.
- Die Leertaste schießt.
- Wird ein Flugzeug getroffen, explodiert es.
- Wenn drei Flugzeuge landen, ist das Spiel zu Ende.

## Ansätze

### 1. Macroquad (gewählt)

Schlankes 2D-Framework mit Sofortmodus-Zeichnen (Rechtecke, Kreise, Linien,
Polygone, Text), Tastatureingabe und eigenem Fenster-/OpenGL-Loop. Miniquad
(darunter) lädt `libX11.so.6` und `libGL.so.1` zur Laufzeit per `dlopen` – die
Bibliotheken sind vorhanden, Entwicklerheader werden nicht gebraucht. Schnelle
Bauzeiten, keine Asset-Pipeline, kein ECS. Genau die richtige Größe für dieses
Spiel.

### 2. Bevy

Vollwertige ECS-Spiel-Engine. Bringt viele Systemabhängigkeiten, lange
Erstkompilierung und viel Architektur für ein Spiel mit einer Kanone, ein paar
Flugzeugen und Partikeln mit. Unverhältnismäßig; verworfen.

### 3. SDL2 / ggez / raylib

Benötigen typischerweise Entwicklerheader bzw. das Bauen von C-Bibliotheken
(`libsdl2-dev`, X11-/GL-Header). Diese fehlen hier, und `sudo` ist
passwortgeschützt. Zusätzliche Hürden ohne Mehrwert; verworfen.

### 4. Terminal-Spiel (crossterm/ratatui)

Braucht keine Grafikbibliotheken, kann aber eine drehbare Kanone, fliegende
Flugzeuge und Partikelexplosionen nicht so darstellen, wie der Auftraggeber es
beschrieben hat. Verworfen.

**Gewählt:** Macroquad, weil es der kleinste Ansatz ist, der die beschriebene
visuelle Spielidee mit den vorhandenen Systembibliotheken direkt umsetzen kann.

## Umfang

Kleines Projekt: ein Cargo-Binärprojekt mit wenigen Quelldateien, einer
testbaren Logikschicht, einer Render-Schicht, einer Handvoll Unit-Tests und einer
kurzen README. Kein Backend, keine Datenhaltung, keine Assets. Der Aufwand liegt
bei wenigen hundert Zeilen Rust.

## Spielbeschreibung (was der Spieler erlebt)

Beim Start öffnet sich ein Fenster von 960×720 Pixeln mit dem Titel
`FLUGABWEHR`. Man sieht einen dunklen Abendhimmel mit ein paar Sternen, unten
einen Bodenstreifen und darauf mittig die Kanone. Oben am Himmel erscheinen
feindliche Flugzeuge in Frontalansicht – man sieht sie von vorne: Flügel links
und rechts, Rumpf und Nase mittig nach unten, helle Silhouette mit roten
Akzenten. Sie sinken rein senkrecht von oben nach unten; sie fliegen nicht von
links nach rechts.

Die Kanone zeigt anfangs senkrecht nach oben. Mit den Pfeiltasten links/rechts
dreht man den Lauf stufenlos im oberen Halbkreis (bis ±80° aus der Senkrechten).
Mit der Leertaste – gehalten für Dauerfeuer im Takt der Abklingzeit – schießt
man glühende Geschosse den Lauf entlang. Trifft ein Geschoss ein Flugzeug,
verschwindet es in einer Explosion aus gelben, orangen und roten Partikeln, und
es gibt 10 Punkte.

Kommt ein Flugzeug am Boden an, gilt es als gelandet: Es verschwindet, der
Bildschirm blitzt kurz rot auf, und der Zähler `LANDUNGEN` steigt. Beim dritten
gelandeten Flugzeug friert das Spiel ein und ein dunkles Overlay zeigt `GAME OVER`,
den erreichten Punktestand und die Hinweise `R: NEUSTART` sowie `ESC: BEENDEN`.
`R` oder `Enter` startet jederzeit (auch mitten im Spiel) ein neues Spiel; `Esc`
beendet das Programm.

Skizze des Bildschirms:

```
+--------------------------------------------------+
| PUNKTE: 30                       LANDUNGEN: 1/3  |
|                                                  |
|            \_(flugzeug)_        (flugzeug)       |
|                 *                                |
|                /                                 |
|                                                  |
|                        \                         |
|                         \                        |
|_________________________|________________________|
|      PFEILTASTEN: DREHEN | LEERTASTE: FEUERN     |
+--------------------------------------------------+
```

## Verhalten im Detail

### Fenster und Koordinaten

- Logische Zeichenfläche: `VIEW_W = 960.0`, `VIEW_H = 720.0`.
- Fenster: 960×720, nicht skalierbar/veränderbar, Titel `FLUGABWEHR`.
- Boden: oberkante bei `GROUND_Y = 660.0`; der Bereich darunter (60 px) ist
  Boden und trägt die Steuerungshinweise.
- Kanonen-Drehpunkt: `CANNON_PIVOT = (480.0, 648.0)` (leicht über der
  Bodenkante), Lauf­länge `BARREL_LEN = 54.0`.
- Pro Frame wird `dt = get_frame_time().min(0.05)` verwendet, damit ein
  Fenster-Hänger keine Sprünge verursacht.

### Zustände

- `Mode::Playing` und `Mode::GameOver`. Das Spiel startet sofort in `Playing`.
- In `Playing` läuft die Simulation (Eingabe, Kanone, Schießen, Flugzeuge,
  Kollisionen, Landungen, Partikel, Timer).
- Beim Erreichen von drei Landungen wechselt der Zustand in `GameOver`.
- In `GameOver` sind Flugzeuge, Geschosse und Kanone eingefroren; Partikel altern
  weiter (Ausblenden) und der rote Lande-Blitz klingt aus. Eingaben zum Drehen
  und Feuern werden ignoriert.
- `R` oder `Enter` (in beiden Zuständen) ersetzt den Spielzustand durch ein
  neues `Game::new(seed)`; `Esc` beendet das Programm in jedem Zustand.

### Eingabe

- `Links` / `Rechts`: Kanone drehen, solange gedrückt. Beide gleichzeitig heben
  sich auf.
- `Leertaste`: feuern; gedrückt halten erlaubt Dauerfeuer im Takt der
  Abklingzeit.
- `R` / `Enter`: Neustart. `Esc`: Beenden.
- Die Logikschicht bekommt nur ein `InputState { rotate_left, rotate_right,
  fire }`; Tastenabfrage und Sonderaktionen (`R`, `Enter`, `Esc`) liegen in der
  Hauptschleife.

### Kanone

- Zielwinkel `aim` im Bogenmaß, `0.0` = senkrecht nach oben, positive Werte
  drehen nach rechts. Richtungsvektor: `dir = (aim.sin(), -aim.cos())`.
- Grenzen: `AIM_LIMIT = 80°` (`1.3962634` rad), also `aim ∈ [-AIM_LIMIT,
  +AIM_LIMIT]`.
- Drehgeschwindigkeit: `ROT_SPEED = 150°/s` (`2.6179939` rad/s).
  - Links: `aim -= ROT_SPEED * dt`; Rechts: `aim += ROT_SPEED * dt`; danach
    auf die Grenzen klemmen.
  - Startwert: `aim = 0.0`.
- Gezeichnet wird ein Sockel plus ein dicker Lauf vom Drehpunkt in Richtung
  `dir` mit Länge `BARREL_LEN`.

### Schießen und Geschosse

- `FIRE_COOLDOWN = 0.18` s. `cooldown` startet bei `0.0`; pro Frame wird um `dt`
  verringert (nicht unter 0). Ist `fire` aktiv, `cooldown == 0` und der Zustand
  `Playing`, wird ein Geschoss erzeugt und `cooldown = FIRE_COOLDOWN` gesetzt.
  Erster Schuss erfolgt also sofort.
- Ein Geschoss startet am Laufende:
  `pivot + dir * (BARREL_LEN + 4.0)` und hat Geschwindigkeit
  `dir * BULLET_SPEED` mit `BULLET_SPEED = 700.0` px/s. Radius `BULLET_RADIUS =
  5.0` px.
- Geschosse bewegen sich gradlinig mit `pos += vel * dt` und werden entfernt,
  sobald sie außerhalb des Bereichs `[-20, VIEW_W+20] × [-20, VIEW_H+20]`
  liegen.
- Beim Abfeuern startet ein kurzer Mündungsblitz (`0.06` s) am Laufende.

### Flugzeuge, Landung und Schwierigkeit

- Ein Flugzeug hat eine Position `(x, y)`, eine Fallgeschwindigkeit und eine
  Trefferradius `PLANE_HIT_RADIUS = 20.0`. Visuell misst es etwa 54 px in der
  Breite und 44 px in der Höhe (`PLANE_HALF_H = 22.0`).
- **Ansicht von vorne (Frontalansicht):** Der Spieler blickt dem Flugzeug
  entgegen; Flügel erstrecken sich links und rechts, Rumpf und Nase sitzen
  mittig und zeigen nach unten zum Boden. Es ist keine seitliche
  Profilansicht.
- Spawn: `x` gleichverteilt in `[40.0, 920.0]`, `y = -PLANE_HALF_H`. Es fällt
  rein senkrecht mit konstanter Geschwindigkeit (`y += speed * dt`), keine
  Horizontalbewegung, kein Wobble, kein Flug von links nach rechts.
- Schwierigkeit hängt an der verstrichenen Spielzeit `elapsed` (Sekunden,
  angehalten im Game-Over-Zustand):
  - Spawn-Intervall: `interval = (1.3 - 0.8 * (elapsed / 45.0)).max(0.5)`
    → 1,3 s am Anfang, 0,5 s ab 45 s.
  - Fallgeschwindigkeit: `base = 110.0 + 2.5 * elapsed`, plus Zufalls-Jitter
    `[-15.0, +15.0]`, geklemmt auf `[90.0, 280.0]` px/s. Start also ca. 95–125
    px/s, später bis 280 px/s.
  - Der Spawn-Timer startet bei `0.0`, sodass das erste Flugzeug sofort beim
    ersten Update erscheint; danach wird jeweils das aktuelle Intervall addiert.
- Landung: Sobald `y + PLANE_HALF_H >= GROUND_Y`, wird das Flugzeug entfernt,
  `landed += 1` und `landing_flash = 0.35` s gesetzt. Erreicht `landed >= 3`,
  wechselt der Zustand sofort in `GameOver`. Ein gelandetes Flugzeug gibt keine
  Punkte und kann nicht mehr getroffen werden.
- Reihenfolge im Update: zuerst Kollisionen prüfen, danach Landungen – ein
  Treffer im letzten Moment vor dem Boden zählt also als Abschuss.

### Kollision und Explosion

- Kreis-Kreis-Test zwischen Geschoss (`BULLET_RADIUS`) und Flugzeug
  (`PLANE_HIT_RADIUS`): Treffer, wenn
  `dist² <= (BULLET_RADIUS + PLANE_HIT_RADIUS)²`, also Abstand ≤ 25 px.
- Bei Treffer: Geschoss und Flugzeug werden entfernt, `score += 10`, und eine
  Explosion entsteht. Pro Explosion werden 20 Partikel erzeugt:
  - Start am Flugzeugmittelpunkt (optional mit kleinem Zufallsversatz),
  - Winkel gleichverteilt in `[0, 2π)`,
  - Geschwindigkeit gleichverteilt in `[60, 280]` px/s,
  - Lebensdauer gleichverteilt in `[0.35, 0.75]` s,
  - Radius gleichverteilt in `[2, 5]` px,
  - Farbe zufällig aus Gelb `#FFD866`, Orange `#FF9F43`, Rot `#FF4D4D`.
- Partikel bewegen sich linear (`pos += vel * dt`), ihre Deckkraft sinkt linear
  mit dem Alter (`1 - age/lifetime`), danach werden sie entfernt.
- Ein Flugzeug kann pro Frame höchstens einmal getroffen werden; weitere
  Geschosse im selben Frame prallen nicht doppelt (sie treffen das entfernte
  Flugzeug nicht mehr).
- Zusätzlich darf ein kurzer aufblitzender Ring oder Screen-Shake die Explosion
  unterstützen – optional, der Partikelburst ist Pflicht.

### HUD, Overlays und Effekte

- HUD oben links: `PUNKTE: {score}`; oben rechts: `LANDUNGEN: {landed}/3`.
  Große, helle Schrift mit dunklem Schatten für Lesbarkeit.
- Dauerhafter Steuerungshinweis unten im Bodenstreifen:
  `PFEILTASTEN: DREHEN | LEERTASTE: FEUERN | R: NEUSTART | ESC: BEENDEN`.
- Lande-Blitz: vollflächiges Rot mit Deckkraft `0.35 * (landing_flash / 0.35)`,
  also linear ausblendend.
- Game-Over-Overlay: abgedunkelter Schleier (schwarz, ca. 60 % Deckkraft) mit
  zentralem Text `GAME OVER`, `PUNKTE: {score}`, `3 FLUGZEUGE GELANDET`,
  `R: NEUSTART | ESC: BEENDEN`.
- Alle Texte sind ASCII (keine Umlaute, keine Pfeilsymbole), damit die
  Macroquad-Standardschrift sie sicher darstellen kann.

### Darstellung

- Himmel: vertikaler Farbverlauf von dunklem Nachtblau oben zu warmem
  Dämmerungsviolett/Rot am Horizont; ein paar feste, dezente Sterne
  (deterministisch aus festem Seed).
- Boden: dunkler Streifen mit heller Horizontlinie; die Kanone sitzt mittig
  darauf.
- Kanone: grauer Sockel (Kreis/Trapez) und dicker, heller Lauf mit dunkler
  Kontur, um den Drehpunkt rotiert.
- Flugzeuge: prozedurale Silhouette in Frontalansicht (von vorne gesehen):
  symmetrische Flügel links und rechts, Rumpf mit Nase mittig nach unten,
  optional Leitwerk dahinter; hell mit roten Markierungen, damit sie als
  feindlich erkennbar sind. Keine seitliche Profilzeichnung.
- Geschosse: leuchtende gelbe Kreise mit kleinem Glow.
- Partikel: gefüllte Kreise in den Explosionsfarben.
- Farben, genaue Polygonpunkte, Schriftgrößen und Sternenanzahl sind
  Gestaltungsfreiheit des Builders, solange die Erkennbarkeit und der Kontrast
  stimmen.

## Technische Architektur

- **Projekt:** Cargo-Binärprojekt direkt in `/home/dima/Testumgebung`,
  Paketname `flugabwehr`, Edition 2021. Ein Git-Repository wird angelegt;
  `/target` kommt in `.gitignore`.
- **Abhängigkeiten:** nur `macroquad = "0.4.16"` (Standardfeatures; Audio ist
  nicht aktiv und wird nicht gebraucht). Keine weiteren Crates; Tests nutzen
  `cargo test` ohne Zusatzabhängigkeiten.
- **Dateien:**
  - `Cargo.toml`, `Cargo.lock`, `.gitignore`
  - `src/main.rs` – Fensterkonfiguration, Hauptschleife, Tastaturabfrage,
    Aufruf von Logik und Rendering, Neustart/Beenden.
  - `src/game.rs` – reine, headless testbare Spiellogik: Konstanten, `Rng`,
    `InputState`, `Mode`, `Cannon`, `Bullet`, `Plane`, `Particle`, `Game`,
    `Game::new(seed)`, `Game::update(dt, input)`, Hilfsfunktionen für
    Schwierigkeit; Unit-Tests inline.
  - `src/render.rs` – alle Makroquad-Zeichenfunktionen; liest nur den
    Spielzustand und zeichnet Himmel, Boden, Kanone, Flugzeuge, Geschosse,
    Partikel, HUD, Blitz und Overlay.
  - `README.md` – deutsch: Was ist das, Voraussetzungen, bauen, starten,
    Steuerung, Regeln, Tests, Hinweis auf erstmaligen Crate-Download.
- **Trennung:** `game.rs` importiert nichts aus Macroquad. Dadurch laufen alle
  Logiktests ohne Display und ohne X11.
- **Zufall:** eigener kleiner deterministischer PRNG (z. B. xorshift64*) in
  `game.rs`, mit `Game::new(seed)` initialisiert; Methoden für `f32` in
  `[0,1)` und Bereiche. Produktion speist einen zeitbasierten Seed ein; Tests
  nutzen feste Seeds. Gleicher Seed + gleiche Eingaben = gleicher Verlauf.
- **Frame-Ablauf in `main.rs`:**
  1. `dt = get_frame_time().min(0.05)`
  2. Tasten in `InputState` übersetzen; `R`/`Enter` → neues Spiel mit neuem
     Seed; `Esc` → beenden.
  3. `game.update(dt, input)`
  4. `render::draw(&game)`
  5. `next_frame().await`
- **Start- und Laufzeitrisiko:** Miniquad 0.4.11 lädt X11/GL per `dlopen`
  (`libX11.so` / `libX11.so.6`, `libGL.so` / `libGL.so.1`); diese Bibliotheken
  sind auf dem System vorhanden. Die README von Macroquad nennt zwar
  `libx11-dev` usw., für den X11-Backend-Pfad von Miniquad sind aber keine
  Header nötig. Falls der erste Build wider Erwarten doch Header verlangt, wird
  das als Blocker gemeldet und nicht durch `sudo`-Installationen umgangen.

## Tests und Verifikation

### Automatische Unit-Tests (`cargo test`)

Alle Logik-Tests laufen ohne Fenster und mit festen Seeds. Abgedeckt werden
mindestens:

1. **Startzustand:** `Playing`, 0 Punkte, 0 Landungen, leere Listen, `aim = 0`.
2. **Drehen und Klemmen:** Links dreht negativ, Rechts positiv; Grenzen
   ±`AIM_LIMIT` werden nicht überschritten; beide Tasten gleichzeitig heben
   sich auf; `dt = 0` ändert nichts.
3. **Richtung:** `aim = 0` zeigt nach oben; positive/negative Winkel zeigen
   korrekt nach rechts/links; der Vektor ist normiert.
4. **Feuern:** Erster Schuss sofort; während der Abklingzeit kein zweiter;
   danach wieder; Startpunkt am Laufende; Geschwindigkeit entlang der
   Blickrichtung; kein Schuss ohne `fire` oder in `GameOver`.
5. **Geschossbewegung:** Position ändert sich gemäß `vel * dt`; Geschosse
   werden außerhalb des Bildschirms entfernt.
6. **Flugzeugbewegung und Landung:** Flugzeug sinkt um `speed * dt`, während
   `x` exakt konstant bleibt (rein senkrechter Fall, keine Links-rechts-Bewegung);
   beim Erreichen des Bodens wird es entfernt, `landed` steigt um 1,
   `landing_flash` wird gesetzt.
7. **Spielende:** Genau die dritte Landung setzt `GameOver`; nach ein oder zwei
   Landungen ist der Zustand noch `Playing`.
8. **Kollision/Treffer:** Überlappendes Geschoss trifft Flugzeug, entfernt
   beide, gibt 10 Punkte und erzeugt Partikel; nicht überlappende bleiben
   unberührt; ein Flugzeug wird pro Frame höchstens einmal getroffen.
9. **Explosionspartikel:** Werden erzeugt, bewegen sich und verschwinden nach
   ihrer Lebensdauer; die Deckkraft-/Alterslogik bleibt im gültigen Bereich.
10. **Schwierigkeit:** Spawn-Intervall sinkt monoton und klemmt bei 0,5 s;
    Fallgeschwindigkeit steigt mit der Zeit und bleibt in den Grenzen; der
    Spawner erzeugt Flugzeuge oben und innerhalb der erlaubten x-Spalte.
11. **Game Over friert ein:** Nach Spielende bewegen sich Flugzeuge/Geschosse
    nicht mehr; Drehen/Feuern wird ignoriert; Partikel altern weiter.
12. **Neustart:** Ein neues Spiel setzt Punkte, Landungen, Modus, Timer und
    Listen zurück; ein neuer Seed liefert einen anderen Zufallsverlauf als der
    alte.
13. **PRNG:** Gleicher Seed liefert gleiche Folge; Werte liegen in den
    geforderten Bereichen; Bereiche mit `low == high` funktionieren.

### End-to-End-Prüfung als echtes Fenster

- `cargo build --release`
- Start unter `DISPLAY=:0` (im Hintergrund), Fenster über `wmctrl -l` bzw.
  `xwininfo` finden, Screenshot mit ImageMagick `import` aufnehmen und ansehen:
  Himmel, Boden, Kanone, HUD, Steuerungshinweis und erste Flugzeuge müssen
  sichtbar sein.
- Tastatureingabe per X11-XTEST (`python-xlib` und `libXtst.so.6` sind
  vorhanden): Rechts-Pfeil halten → Screenshot zeigt gedrehten Lauf;
  Leertaste halten → Screenshot zeigt Geschosse/Mündungsblitz; abwechselnd
  drehen und feuern, bis ein Flugzeug getroffen wird → Screenshot zeigt
  Explosion und/oder gestiegenen Punktestand.
- Ohne Eingabe warten, bis drei Flugzeuge landen → Screenshot zeigt
  `GAME OVER`-Overlay mit Punktestand; danach `R` per XTEST drücken →
  Screenshot zeigt neues Spiel mit 0 Punkten und 0 Landungen.
- `Esc` per XTEST drücken → Prozess endet sauber.
- Falls XTEST im konkreten Setup nicht funktioniert, wird die Eingabe nicht
  vorgetäuscht: Dann werden Darstellung und Game-Over-Ablauf per Screenshot
  geprüft und die Eingabe-/Trefferpfade über die Unit-Tests abgedeckt; der
  Nutzer wird gebeten, die Steuerung kurz selbst anzuspielen.

## Was dem Builder überlassen bleibt

- Genaue Farbwerte, Polygonpunkte der frontalen Flugzeug-Silhouette und der
  Kanonenform, Sternenanzahl und Schriftgrößen (im Rahmen der
  Darstellungsvorgaben).
- Interne Aufteilung der Hilfsfunktionen und genaue Reihenfolge der
  Vektoraufräumarbeiten, solange die beschriebene Update-Reihenfolge und
  Spielregeln erhalten bleiben.
- Genaue Partikelanzahl zwischen 15 und 25 (Standard 20) und optionale
  Zusatzeffekte wie kurzer Schockwellenring, solange der Partikelburst klar
  sichtbar ist.
- Wortlaut der README und der Testnamen.
- Genaue Technik für den zeitbasierten Start-Seed (muss nur bei jedem Start und
  Neustart verschieden sein).
- Alle Mikro-Tuningwerte, die nicht in den Tests festgeschrieben sind, dürfen
  verändert werden, wenn Spielgefühl und Tests stimmen.
