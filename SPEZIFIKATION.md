# Floraunis: Spezifikation 0.4

Stand: 25.12.2026. Status: Entwurf vor Phase 1, enthält keinen Code.

**Zweck:** Grundlage für die Umsetzung. Wer programmiert, arbeitet nur mit diesem Dokument und allgemeiner Fachliteratur.

**Zahlen:** Mit (S) markierte Werte sind Startwerte. Sie dürfen nach Messungen geändert werden, die Regeln dahinter nur bewusst und mit Vermerk.

## 1. Spielkern

Der Spieler erbt ein überwuchertes Gewächshaus mit **Floraunis**, unbekannten Wesen, halb Tier, halb Pflanze (Einzahl: das Florauni). Er steuert sie nicht, sondern pflegt, unterrichtet und versteht sie.

- **Plattform:** PC (Windows, Linux), 2D, offline spielbar.
- **Population:** Start mit 2 Floraunis, Ziel 5 bis 10 gleichzeitig.
- **Tagesablauf:** morgens nachsehen, tagsüber pflegen und lehren, nachts Träume beobachten.
- **Leitsatz:** Jedes wichtige Verhalten hat einen Grund, den der Spieler sehen oder herausfinden kann.

**Umfang der ersten spielbaren Fassung:** ein Glashaus mit 3 Klimazonen, 12 Objektarten, 10 getestete Wörter, 1 Krankheit, Vererbung, Gehirn-Inspektor.

**Nicht enthalten:** Sprachmodell, Mehrspieler, Modding, weitere Räume, GPU-Berechnung der Gehirne.

## 2. Zeit und Ablauf

- Die Simulation läuft in festen Schritten: 10 pro Sekunde (S).
- Ein Spieltag dauert 20 Minuten (S), also 12.000 Schritte. Davon sind 30 % Nacht (S).
- Alle Raten sind in Spielzeit angegeben, nicht in Schritten.

Reihenfolge in jedem Schritt:

1. Eingaben des Spielers übernehmen
2. Klima und Objekte
3. Wahrnehmung aller Floraunis
4. Stoffwechsel aller Floraunis
5. Lernen aus abgeschlossenen Handlungen
6. Entscheidung
7. Handlungen ausführen, Folgen anwenden

Regeln:

- Jede Phase liest einen festen Ausgangszustand und wendet Änderungen gesammelt an. Die Reihenfolge der Floraunis darf kein Ergebnis beeinflussen.
- Jedes Florauni denkt gleich oft.
- Streiten zwei Floraunis um ein Objekt, entscheidet der Zufallsstrom der Welt.

## 3. Welt

### 3.1 Klimazonen

| Zone | Licht | Wärme | Feuchte |
|---|---|---|---|
| Warmhaus | hoch | hoch | hoch |
| Kalthaus | mittel | niedrig | mittel |
| Schattenkeller | niedrig | mittel | hoch |

Der Spieler regelt je Zone Licht, Heizung, Bewässerung und Lüftung. Werte ändern sich träge und gleichen sich zwischen offenen Zonen langsam an.

### 3.2 Objekte

| Objekt | Wirkung auf Floraunis |
|---|---|
| Wasserschale | trinken; leert sich |
| Tropfquelle | trinken; nur bei laufender Bewässerung |
| Nährbeet | fressen; wächst nach |
| Süßkapsel | fressen; viel Energie, selten, tragbar |
| Bitterblatt | fressen; leicht giftig |
| Heilkraut | fressen; stärkt die Abwehr, wenig Nahrung |
| Wärmelampe | wärmt in der Nähe, schmerzt bei Berührung |
| Schattenmatte | schützt vor Licht und Hitze |
| Moosnest | Ruhe und schnellere Erholung |
| Klangschote | betätigen macht ein Geräusch, stillt Neugier |
| Rollkugel | schieben und tragen, stillt Neugier |
| Lüftungshebel | betätigen öffnet oder schließt die Lüftung |

Regeln für jedes Objekt:

- **Nutzen-Check:** Ein automatischer Test führt jede vorgesehene Nutzung mit passendem Bedürfnis aus. Das Gesamtergebnis muss das beabsichtigte Vorzeichen haben.
- **Garantiertes Ende:** Jede Nutzung endet mit Erfolg, Fehlschlag oder Zeitablauf und gibt das Objekt wieder frei.
- Verschwindet ein Objekt, werden alle Verweise darauf ungültig, auch in der Erinnerung der Floraunis.

### 3.3 Aufbau des Gewächshauses

![Konzeptskizze des verwilderten Gewächshauses](docs/gewaechshaus-konzept.png)

Das Gewächshaus ist groß, verlassen und überwuchert. Ein Baum ist durch das Dach gewachsen, Scheiben sind zerbrochen, das Eisen rostet. Die Skizze zeigt Aufteilung und Stimmung, Beschriftungen gibt es im Spiel nicht.

| Bereich | Ebenen | Objekte |
|---|---|---|
| Kalthaus | Boden, Steinterrasse mit Stufe | Heilkraut, Wasserschale, Rollkugel, Lüftungshebel |
| Warmhaus | Boden, Eisengalerie, begehbarer Ast | Nährbeet, Süßkapsel, Tropfquelle, Wärmelampe, Schattenmatte, Bitterblatt |
| Schattenkeller | Gewölbe mit Säulen und Teich | Moosnest, Klangschote |
| Verfallener Flügel | gesperrt | in der ersten Fassung nur Kulisse |

- Ein Durchgang verbindet Kalthaus und Warmhaus. Eine Wurzel führt als Rampe vom Kalthaus in den Keller, eine weitere vom Warmhausboden zur Galerie.
- Die Süßkapsel hängt am Ast und fällt reif zu Boden.
- Der Teich ist Kulisse und keine Wasserquelle.
- Floraunis bewegen sich auf festen Wegen, die Boden, Rampen und Ebenen verbinden. Jedes Objekt muss über einen Weg erreichbar sein, ein automatischer Test prüft das.
- Wasser, Futter, Wärme und Ruhe liegen verteilt, damit Ortskenntnis nützlich ist. Kein Grundbedürfnis darf allein wegen der Entfernung unerfüllbar sein.
- Phase 1 bis 3 nutzen eine kleine, ebene Testwelt. Die große Welt entsteht in Phase 4: erst Kalthaus und Warmhaus, dann der Keller.

## 4. Floraunis: Körper und Stoffwechsel

### 4.1 Gestalt und Leben

Klein, vierbeinig, mit Moosfell und großen Blattohren. Haltung und Farbe der Ohren zeigen Stimmung und Gesundheit. Einzelheiten stehen in 4.5.

| Lebensphase | Dauer (S) | Besonderheit |
|---|---|---|
| Keimling | 2 Tage | kleines Gedächtnis, lernt schnell |
| Jungwesen | 6 Tage | volles Gedächtnis ab Ende der Phase |
| Erwachsen | 24 Tage | kann sich vermehren |
| Alt | etwa 8 Tage | langsamer, anfälliger |

### 4.2 Bedürfnisse

Sieben Bedürfnisse, jeweils von 0 (erfüllt) bis 1 (kritisch): **Wasser, Nährstoffe, Licht, Wärme, Ruhe, Nähe, Neugier**. Dazu kommen die Zustände **Schmerz** und **Angst**.

Licht, Wärme und Nähe haben einen Wohlfühlbereich. Zu viel erzeugt ebenso Bedarf wie zu wenig, die Richtung bleibt für das Florauni spürbar.

### 4.3 Stoffe

| Stoff | Quelle | Verbrauch und Wirkung |
|---|---|---|
| Wasser | trinken | sinkt ständig, schneller bei Hitze |
| Nährsaft | fressen | wird mit Licht zu Energie |
| Energie | Nährsaft und Licht | treibt Bewegung und Heilung an |
| Müdstoff | Wachsein, Bewegung | baut sich im Schlaf ab |
| Unruhe | Schmerz, Angst, Mangel | senkt Lernbereitschaft, verbraucht Energie |
| Bindungsstoff | Nähe, Streicheln, Lob | senkt Unruhe, verstärkt soziales Lernen |
| Gift | Bitterblatt | schadet der Gesundheit, baut sich langsam ab |
| Sporenlast | Ansteckung, Schimmelklima | verursacht Grauschimmel |
| Abwehrstoff | Gesundheit, Heilkraut | senkt die Sporenlast |

Regeln:

- Stoffmengen sind Gleitkommazahlen von 0 bis zu einer Obergrenze je Stoff und werden zentral begrenzt.
- Alle Umwandlungen eines Schritts rechnen mit demselben Ausgangszustand. Reicht ein Stoff nicht für alle, wird anteilig gekürzt.
- Umwandlungen erzeugen nie mehr, als ihre Ausgangsstoffe hergeben. Quellen von außen sind ausdrücklich gekennzeichnet.
- Bedürfnisse werden aus Stoffen, Klima und Erlebnissen berechnet, nicht getrennt geführt.
- Kein Wert darf im normalen Leben dauerhaft an seiner Grenze kleben.

### 4.4 Gesundheit und Krankheit

- Gesundheit liegt zwischen 0 und 1. Kritischer Mangel, Gift und Sporen senken sie, Energie und Ruhe heben sie. Bei 0 stirbt das Florauni.
- **Grauschimmel** entsteht bei kühlem, feuchtem Klima und durch Nähe zu Erkrankten.
- **Anzeichen in dieser Reihenfolge:** matte Ohren, graue Flecken, Husten, Rückzug.
- **Behandlung:** trocken und warm halten, Heilkraut geben, absondern.
- Vor einem Tod gibt es mindestens einen halben Spieltag (S) deutliche Anzeichen.

### 4.5 Aussehen und Ausdruck

![Konzeptskizze eines Florauni mit Stimmungen und Varianten](docs/florauni-konzept.png)

Die Skizze legt Körperbau und Ausdruck fest, nicht die endgültige Grafikqualität.

**Feste Merkmale**, auch bei allen Zuchtvarianten:

- großer Kopf, kurzer Hals, kompakter Körper, kurze Schnauze, große Augen
- wolliges Moosfell mit hellen Blattadern
- zwei seitlich getragene Blattohren mit kleinen Nebenblättern, am Ansatz in Fellfarbe, zur Spitze in Blattfarbe
- eingerollter Rankenschwanz mit kleinen Trieben, kein blattförmiger Schweif
- runde, weiche Pfoten mit drei Zehen
- keine Blätter an Hals, Brust oder Beinen, keine cremefarbene Grundfarbe

**Vererbbar:** Fell- und Blattfarbe, Muster, Körperbau, Länge, Breite und Haltung der Ohren, Nebenblätter. Aussehen und Charakter vererben sich getrennt. Die Linien in der Skizze sind Beispiele.

| Zustand | Ohren | Körper und Gesicht |
|---|---|---|
| zufrieden | offen, satte Farbe | aufrecht, Schwanz eingerollt |
| durstig | welk, blass, hängend | Kopf tief, müde Augen |
| ängstlich | schmal, angelegt | geduckt, große Augen |
| schlafend | locker abgelegt | eingerollt, Nase am Schwanz |
| krank | matt, hängend | graue Flecken im Fell |
| aufmerksam | zum Reiz gedreht | Blick folgt |

Beide Ohren bewegen sich einzeln. Sie zeigen, worauf das Florauni gerade achtet, und nutzen dafür die echten Werte aus der Simulation.

## 5. Gehirn

### 5.1 Überblick

Jedes Florauni hat ein eigenes kleines Netz auf der CPU. Wahrnehmung und Gedächtnis sind angeboren und fest. Bewertung, Vorhersage und Wörter lernen im Spiel weiter.

### 5.2 Eingaben: Lage (50 Werte)

| Gruppe | Anzahl |
|---|---|
| Bedürfnisse | 7 |
| Änderung der Bedürfnisse | 7 |
| Schmerz, Angst, Gesundheit | 3 |
| Licht, Wärme, Feuchte, Tageszeit | 4 |
| Spieler: Nähe, Berührung, Lob, Abbruch, Zeigen | 5 |
| letzte Handlung | 12 |
| Erfolg der letzten Handlung | 1 |
| Artgenossen: Nähe, Vertrautheit, Rufe | 3 |
| Kurzmerkmale des aktuellen Ziels | 8 |

### 5.3 Eingaben: je Objekt (20 Werte)

Feuchte, süßer Duft, bitterer Duft, Wärme, Helligkeit, Größe, Bewegung, Lebendigkeit, Artgenosse, Vertrautheit, Entfernung, Erreichbarkeit, wird gezeigt, Neuheit, Geräusch, wird getragen, dazu 4 Formmerkmale.

Ein Florauni betrachtet bis zu 8 Objekte (S) plus sich selbst. Auch der Spieler und Artgenossen gelten als Objekte. Erinnerte Objekte zählen mit, ihre Sicherheit nimmt mit der Zeit ab.

### 5.4 Handlungen (12)

Warten, Ruhen, Hingehen, Weggehen, Untersuchen, Trinken, Fressen, Aufnehmen, Ablegen, Betätigen, Rufen, Anschmiegen.

Unmögliche Kombinationen werden vor der Wahl ausgeschlossen. Für Trinken, Fressen und Ähnliches gehört das Hingehen zur Handlung.

### 5.5 Aufbau

| Teil | Größe | Gewichte | lernt |
|---|---|---|---|
| Gedächtnis | 50 Eingaben, 64 rückgekoppelte Neuronen mit eigener Trägheit | 7.424 | nein |
| Mischschicht | 64 + 20 Eingaben, 32 Neuronen, je Objekt berechnet | 2.720 | nein |
| Bewertung | 32 Eingaben, 12 Handlungen | 396 | ja |
| Vorhersage | 32 + 12 Eingaben, 7 Bedürfnisse | 315 | ja |
| Wortverknüpfung | 32 Wörter zu 20 Merkmalen und 12 Handlungen | 1.024 | ja |
| **Summe** | | **11.879** | 1.735 |

Keimlinge nutzen 40 der 64 Gedächtnisneuronen (S). Die übrigen kommen bis zum Ende der Jungphase schrittweise und mit sanft steigendem Einfluss dazu.

### 5.6 Entscheidung

Der **Antrieb** jeder Kombination aus Objekt und Handlung ist die Summe aus:

- gelerntem Wert
- Neugierbonus: hoch bei Neuem und bei unsicherer Vorhersage
- Haltebonus: nur für die laufende Handlung
- Bitte: siehe 5.8

Meist gewinnt der höchste Antrieb. Mit kleiner, vom Charakter abhängiger Wahrscheinlichkeit wird eine der nächstbesten Möglichkeiten gewählt.

Eine Handlung läuft, bis sie gelingt, scheitert, ihre Zeit abläuft oder eine andere den Haltebonus klar übertrifft. Schmerz unterbricht immer.

### 5.7 Lernen

1. **Wohlbefinden** ist die gewichtete Summe der erfüllten Bedürfnisse, abzüglich Schmerz und Angst. Große Not zählt überproportional.
2. **Ergebnis** einer Handlung ist die Änderung des Wohlbefindens, bereinigt um das, was ohne Handlung ohnehin geschehen wäre, plus Lob oder Abbruch des Spielers.
3. **Überraschung** ist Ergebnis minus erwarteter Wert.
4. Überraschung mal **Lernspur** ändert die Gewichte. Die Lernspur gehört genau zur ausgeführten Handlung mit ihrem Ziel und klingt mit einer Halbwertszeit von 5 Sekunden (S) ab.

Regeln:

- Gewichte können steigen und fallen und sind begrenzt.
- Abgebrochene, erzwungene oder reflexhafte Handlungen bekommen kein fremdes Lob.
- Die Vorhersage lernt aus der tatsächlichen Änderung jedes Bedürfnisses.
- Starke Unruhe bremst feines Lernen, einzelne schmerzhafte Erlebnisse prägen trotzdem stark.
- Lob nutzt sich bei schneller Wiederholung ab und kann echten Schaden nicht überdecken.

**Lerntempo:** gelobte Wörter nach 3 bis 5 Versuchen, Alltag nach 5 bis 10, starke Erlebnisse nach 1 bis 2 (S).

### 5.8 Bitten und Folgsamkeit

**Bitte = Wortpassung × Folgsamkeit × Vertrauen × (1 − Notdruck)**

- **Wortpassung:** wie gut gehörte Wörter und Zeigen zu Objekt und Handlung passen.
- **Folgsamkeit:** angeboren, mindestens 0,2 (S), damit jedes Florauni erreichbar bleibt.
- **Vertrauen:** von 0 bis 1, Start bei 0,6 (S). Es steigt durch gute und sinkt durch schlechte Erfahrungen mit dem Spieler.
- **Notdruck:** 0 unterhalb der angeborenen Notschwelle, steigt bis 1 bei kritischem Bedürfnis, Schmerz oder Angst.

Sichtbare Reaktionen:

| Lage | Reaktion |
|---|---|
| Wort unbekannt | sieht den Spieler fragend an, probiert etwas |
| verstanden, leichte Bedürfnisse | folgt |
| verstanden, starke Not | zeigt die Not an den Ohren und sorgt für sich |
| oft grundlos gerufen | reagiert langsamer |
| geringes Vertrauen | zögert, hält Abstand |

### 5.9 Wörter

- Der Spieler tippt Wörter und kann dabei zeigen. Das Florauni kennt höchstens 32 Wörter.
- Es verknüpft ein Wort mit Merkmalen und Handlungen, die über mehrere Situationen hinweg gemeinsam auftreten. Zeigen zählt am stärksten.
- Verstanden werden einzelne Wörter und Paare aus Handlung und Objekt.
- Leere Eingaben werden verworfen. Alle Floraunis in Hörweite hören dasselbe.
- Ist der Wortschatz voll, weicht das am wenigsten genutzte Wort.
- **Testwörter:** komm, weg, nimm, trink, friss, ruh, Wasser, Nest, Kugel, Lampe.

### 5.10 Schlaf und Träume

- Lernende Gewichte bestehen aus einem **Tagesanteil** und einem **festen Anteil**. Der Tagesanteil verblasst langsam.
- Im Schlaf werden 5 bis 20 (S) besonders überraschende Erlebnisse erneut durchgespielt.
- Träume laufen auf einer Kopie. Sie verändern weder Körper noch Welt.
- Danach wandert ein Teil des Tagesanteils in den festen Anteil. Würde das Ergebnis geprüfte frühere Erlebnisse deutlich schlechter bewerten, wird es verworfen.
- Der Spieler sieht Träume als einfache Bilder der beteiligten Objekte und Gefühle.
- Ohne Schlaf lernt ein Florauni weiter, vergisst aber mehr.

### 5.11 Angeborene Neigungen

Sie sind schwach und können überlernt werden: bei Durst Feuchtes suchen, bei Hunger süßen Duft, bei Müdigkeit Ruhe, bei Schmerz Abstand, bei Einsamkeit Nähe. Der Spieler wird von Geburt an als angenehm empfunden.

## 6. Gene und Vermehrung

### 6.1 Genom

- Jedes Merkmal hat **zwei Anlagen**, eine von jedem Elternteil. Je nach Merkmal zählt der Mittelwert, oder eine Anlage überdeckt die andere. So können Merkmale Generationen überspringen.
- Jedes Gen hat Art, erlaubten Bereich, Einschaltphase und Mutationsschritt.

| Gengruppe | Beispiele |
|---|---|
| Aussehen | Farbe, Muster, Ohrform, Größe |
| Stoffwechsel | Verbrauch, Wohlfühlbereiche, Abwehr |
| Gehirn | Stärke und Trägheit einzelner Netzbereiche, Lerntempo |
| Charakter | siehe 6.2 |
| Leben | Dauer der Phasen, Fruchtbarkeit |

Alle Floraunis teilen einen **Grundbauplan** für die festen Gewichte. Gene verändern ihn bereichsweise. Gene, die den Aufbau selbst verändern, sind in dieser Fassung nicht vorgesehen.

### 6.2 Charakter

| Gen | niedrig | hoch |
|---|---|---|
| Bindung | selbstständig | anhänglich |
| Folgsamkeit | wägt Bitten ab | folgt gern |
| Lobwirkung | lernt aus eigener Erfahrung | lernt durch Lob |
| Aufmerksamkeit | schaut, wenn es passt | schaut sofort |
| Notschwelle | sorgt früh für sich | stellt sich lange zurück |
| Eigenantrieb | ruhig | erkundet viel |
| Ängstlichkeit | mutig | vorsichtig |

- Die ersten beiden Floraunis sind folgsam und anhänglich. Eigenwilligere Linien entstehen durch Zucht und Mutation.
- **Ausgleich:** Folgsame lernen Wörter schneller. Eigenwillige versorgen sich besser und entdecken mehr.
- Gelerntes wird nicht vererbt. Jungwesen lernen aber durch Zusehen bei vertrauten Erwachsenen, mit einem Viertel der Wirkung eigener Erfahrung (S).

### 6.3 Vermehrung

1. Zwei gesunde, vertraute Erwachsene tauschen Pollen.
2. Eines bildet nach 1 Tag (S) eine Samenkapsel.
3. Der Spieler setzt sie in ein Beet. Sie keimt nach 2 Tagen (S), das Klima beeinflusst die Dauer.

Sind 10 Floraunis vorhanden (S), ruhen neue Kapseln, bis Platz ist.

### 6.4 Vererbung und Prüfung

- Aus jedem Anlagenpaar eines Elternteils wird eine zufällig weitergegeben. Benachbarte Gene bleiben häufiger zusammen.
- Mutation betrifft im Mittel 1 bis 2 Gene je Nachkomme (S), meist in kleinen Schritten.
- **Vor der Keimung** wird jedes Genom geprüft: vollständig, im erlaubten Bereich, lebensfähig in einer kurzen Probesimulation. Fehler werden durch die Anlage eines Elternteils ersetzt.
- Jedes Florauni startet mit einem klar definierten Gehirnzustand.

## 7. Spieler und Anzeige

| Handlung | Wirkung |
|---|---|
| Zeigen | lenkt Aufmerksamkeit, hilft bei Wörtern |
| Streicheln | Nähe, Bindung, Lob |
| Loben | bestärkt die gerade abgeschlossene Handlung |
| Abbrechen | mildes Nein, ohne Schmerz |
| Sprechen | Wort oder Wortpaar |
| Tragen | Objekte und Keimlinge versetzen |
| Klima regeln | siehe 3.1 |
| Behandeln | Heilkraut anbieten, absondern |

**Ansicht.** Die Kamera lässt sich verschieben und zoomen und kann einem Florauni folgen. Eine schmale Leiste zeigt alle Floraunis mit Aufenthaltsort und dringendstem Bedürfnis. Ein Klick springt dorthin.

**Gehirn-Inspektor.** Für ein ausgewähltes Florauni zeigt er:

- die drei stärksten Möglichkeiten und woraus sich ihr Antrieb zusammensetzt
- Erwartung und tatsächliches Ergebnis der letzten Handlung
- bekannte Wörter mit Sicherheit
- Bedürfnisse, Stoffe und Vertrauen im Verlauf
- einen Satz in Alltagssprache, etwa: „Wollte zur Kugel, aber der Durst war stärker.“

Der Satz entsteht aus Textbausteinen und den echten Entscheidungswerten. Es gibt zwei Fassungen:

![Konzeptskizze des Gehirn-Inspektors mit Beispielwerten](docs/gehirn-inspektor-konzept.png)

- **Im Spiel:** Gedankenblase mit den abgewogenen Objekten, der Satz, das dringendste Bedürfnis und das Vertrauen. Balken und Worte wie „stark“, keine Zahlen. „Warum hat es das getan?“ erklärt die Gründe in einfachen Worten.
- **Für die Entwicklung:** alle Angaben mit Zahlen, dazu die Rechnung der Bitte aus 5.8 und die Aktivität des Gedächtnisses. Der Verlauf lässt sich zwischen allen Bedürfnissen, Stoffen und Vertrauen umschalten.

Beide Fassungen lesen dieselben Entscheidungswerte und verändern sie nie. In Phase 2 genügt eine Textausgabe mit den Angaben der vollständigen Fassung, die Oberfläche folgt in Phase 4. Alle Zahlen in der Skizze sind Beispiele.

## 8. Technik

- **Rust** für Simulation, Gehirn, Stoffwechsel, Gene und Werkzeuge.
- **Godot 4** für Darstellung, Ton und Bedienung, angebunden über `godot-rust`.
- Die Simulation kennt Godot nicht und läuft auch ohne Fenster.

| Baustein | Aufgabe |
|---|---|
| Simulation | Welt, Zeit, Floraunis, Speicherstände |
| Gehirn | Netz, Lernen, Träume |
| Gene | Vererbung, Prüfung |
| Labor | Tests ohne Grafik, Evolution, Messungen |
| Spiel | Verbindung zu Godot |

Vorgaben:

- **Wiederholbarkeit:** Gleicher Startwert und gleiche Eingaben ergeben auf derselben Plattform und Programmfassung denselben Lauf. Gleichheit zwischen Windows und Linux ist ein Ziel, aber nicht zugesagt.
- Jedes Teilsystem und jedes Florauni hat einen eigenen Zufallsstrom.
- Jedes Objekt und Florauni hat eine feste, nie wiederverwendete Kennung.
- Gehirndaten liegen so im Speicher, dass viele Gehirne gemeinsam berechnet werden können.
- Speicherstände haben eine Versionsnummer und enthalten auch die Zufallsströme.
- Ein Schritt mit 10 Floraunis braucht auf einem durchschnittlichen PC höchstens 5 ms (S).
- Der Code bleibt einfach: wenige Abhängigkeiten, kein `unsafe` ohne Begründung.

**Grafik:**

- 2D-Seitenansicht mit mehreren Ebenen. Stil: weich und niedlich, runde Formen, farbige Konturen, sanfte Schattierung.
- Jedes Florauni besteht aus Einzelteilen an einem 2D-Skelett. Ein Satz Teile reicht für alle, Gene verändern Farbe, Form und Größe.
- Zwei Beine liegen vor dem Körper, zwei dahinter, die hinteren sind dunkler und stehen etwas höher.
- Wenige Grundanimationen werden mit berechneter Bewegung gemischt: Atmen, Blicken, Ohren drehen, Nachschwingen von Ohren und Schwanz.
- Die Grafik liest nur Werte aus der Simulation und verändert sie nie.
- Phase 1 bis 3 nutzen einfache Formen. Die endgültigen Teile entstehen für Phase 4.

**Evolution vor dem Release:** Das Labor sucht auf der CPU einen guten Grundbauplan und Startgene, eine Welt je Kern. Bewertet werden Überleben, Lernfähigkeit, Folgsamkeit und Vielfalt. Eine GPU-Fassung kommt nur, wenn Messungen sie rechtfertigen.

## 9. Tests und Abnahme

„8 von 10“ heißt immer: mindestens 80 % über 100 unabhängige Startwerte.

| Phase | Abnahme |
|---|---|
| 1 Stoffwechsel | 100 Tage (1,2 Mio. Schritte) ohne entgleiste oder festklebende Werte; bei guter Versorgung überleben alle |
| 2 Gehirn | Durstige finden Wasser in 8 von 10 Fällen und klar öfter als bei Zufallswahl |
| 2 Gehirn | drei Wörter nach je 5 gelobten Versuchen, danach 8 von 10 befolgt |
| 2 Gehirn | bei starkem Durst geht Trinken in 8 von 10 Fällen vor |
| 2 Gehirn | Gelerntes hält nach 3 Tagen ohne Übung noch in 7 von 10 Fällen |
| 3 Genetik | 50 Generationen ohne Absturz; 100.000 zufällig veränderte Genome werden repariert oder abgewiesen |
| 3 Genetik | Nachkommen ähneln Eltern im Verhalten messbar mehr als Fremden |
| 3 Genetik | Testspieler ordnen Charaktere in 8 von 10 Fällen richtig ein |
| 4 Ausschnitt | Testspieler unterscheiden ihre Floraunis am Verhalten und wollen freiwillig weiterspielen |

**Vergleiche in Phase 2:** Zufallswahl, feste Regeln ohne Lernen und dasselbe Gehirn ohne Gedächtnis. Bringt das Gedächtnis keinen messbaren Vorteil, entfällt es.

**Durchgehend:**

- Aufzeichnung und Wiedergabe mit Prüfsumme je Phase, um die erste Abweichung zu finden
- Speichern, Laden und Weiterlaufen muss einem ununterbrochenen Lauf gleichen
- Änderungen werden mit denselben Startwerten vorher und nachher verglichen
- überwacht werden Lernzeit, Festhängen, Dauer kritischer Bedürfnisse, Überleben, Befolgen von Bitten

## 10. Reihenfolge der Umsetzung

1. Labor, feste Zeitschritte, Wiederholbarkeit
2. Stoffwechsel mit einem Florauni, ohne Gehirn
3. kleine Testwelt mit Wasserschale, Nährbeet, Moosnest und Wärmelampe
4. Gehirn, Lernen, Textfassung des Inspektors
5. Wörter, Bitten, Schlaf
6. Gene, Vermehrung, Evolution
7. Godot-Oberfläche mit Kamera, Animation, Kalthaus und Warmhaus, dann Keller, alle Objekte, Krankheit

## 11. Risiken und offene Punkte

| Risiko | Gegenmittel |
|---|---|
| Lernen ist nicht sichtbar | Inspektor und Ohren früh testen |
| Nur 1.735 lernende Gewichte reichen nicht | in Phase 2 die Mischschicht vergrößern oder mitlernen lassen |
| Folgsame wirken ferngesteuert | Eigenantrieb, Notschwelle und sichtbare Gründe abstimmen |
| Weite Wege überfordern die Floraunis | Wegzeiten messen, Objekte näher rücken oder doppelt anbieten |
| Alle züchten nur Folgsame | Vorteile eigenwilliger Floraunis messen und stärken |
| Rust erschwert den Einstieg für Mitwirkende | einfacher Code, kurze Erklärung je Baustein |

**Offen:** Ton, Umgang mit dem Tod im Spielton, Vertrieb, Lizenz des Projekts.

## 12. Eigenständigkeit

- Namen, Figuren, Grafiken, Töne, Texte, Daten, Formate und Zahlenwerte entstehen neu für dieses Projekt.
- Bei der Umsetzung werden keine Quelltexte, Daten oder technischen Unterlagen anderer Spiele herangezogen.
- Jede verwendete Quelle und Bibliothek wird mit Lizenz in einer Liste geführt.
