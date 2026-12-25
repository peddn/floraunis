# Floraunis

Ein Spiel um lernende Wesen, die Floraunis, halb Tier, halb Pflanze, in einem überwucherten Gewächshaus. Du steuerst sie nicht, sondern pflegst, unterrichtest und verstehst sie.

![Konzeptskizze eines Florauni](docs/florauni-konzept.png)

![Konzeptskizze des Gewächshauses](docs/gewaechshaus-konzept.png)

- Jedes Florauni hat ein eigenes kleines neuronales Netz, das im Spiel weiterlernt.
- Ein Stoffwechsel erzeugt Bedürfnisse, und aus ihrer Befriedigung lernt das Florauni.
- Charakter ist erblich: von anhänglich und folgsam bis eigenwillig.
- Alles läuft offline auf der CPU, ohne Sprachmodell.

## Stand

Phase 1. Der Entwurf steht in [SPEZIFIKATION.md](SPEZIFIKATION.md), umgesetzt sind daraus die Schritte 1 und 2 aus Abschnitt 10:

- Labor, feste Zeitschritte, Wiederholbarkeit mit Aufzeichnung, Wiedergabe und Speicherständen
- Stoffwechsel eines Florauni ohne Gehirn

Gehirn, Objekte, Gene, Lebensphasen und Grafik fehlen noch. Bis dahin versorgt eine einfache Pflegeregel im Labor das Florauni.

Geplant sind Rust für die Simulation und Godot 4 für Darstellung und Bedienung, zuerst für Windows und Linux.

## Ausprobieren

Nötig ist nur [Rust](https://www.rust-lang.org) ab Version 1.88.

```bash
cargo test
```

```bash
cargo run --release -p labor -- lauf --tage 10 --ohne wasser
```

```bash
cargo run --release -p labor -- abnahme
```

`cargo run --release -p labor -- hilfe` zeigt alle Befehle.

| Ordner | Inhalt |
|---|---|
| `simulation` | Welt, Zeit, Klima, Stoffwechsel, Speicherstände. Kennt keine Grafik. |
| `labor` | Pflegeregel, Messungen, Aufzeichnung, Abnahme |

## Mitwirken

Dieses Projekt entsteht eigenständig. Bitte keine Quelltexte, Daten, Grafiken oder Namen aus anderen Spielen einbringen.

## Lizenz

Noch nicht festgelegt. Bis dahin sind alle Rechte vorbehalten.
