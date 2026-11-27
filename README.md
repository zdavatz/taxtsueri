# taxtsueri

Steuererklärung für die Stadt Tsüri einreichen.

Rust-Werkzeug, das aus den Daten einer Zürcher Steuererklärung eine
validierungsfähige XML-Datei für die elektronische Einreichung erzeugt — für
**beide** Personenkategorien:

- **Natürliche Personen (NP)** → **eCH-0119** «E-Tax Filing»
- **Juristische Personen (JP)** → **eCH-0276** «E-Bilanz und E-Tax JP»

Dazu die **MWST-Abrechnung** für die ESTV → **eCH-0217** «E-MWST» V2.0.0 und ein
**EBICS-Client**, der die camt.053-Kontoauszüge direkt bei der Bank abholt.

## Standards

- **eCH-0119** «E-Tax Filing» — Austauschformat der Steuermeldung natürlicher
  Personen; kantonale Ergänzungen über `cantonExtensionType`.
- **eCH-0196** «eSteuerauszug» — maschinenlesbarer Bankauszug (PDF mit
  eingebettetem XML/Barcode).
- **eCH-0276** «E-Bilanz und E-Tax JP» — Austauschformat für **juristische
  Personen** (Bilanz, Erfolgsrechnung, Gewinn-/Kapitalsteuer), von eCH + SSK.
- **eCH-0217** «Spezifikation E-MWST» — elektronische **MWST-Abrechnung** für das
  ESTV-Portal SuisseTax. Der Import in «MWST abrechnen» akzeptiert **ausschliesslich
  Version 2.0.0**; ältere Versionen und abweichende Strukturen werden nicht mehr
  verarbeitet.
- **eCH-0044 / 0010 / 0011 / 0007** — Basisstandards für Personen-, Adress-
  und Gemeindedaten, auf denen eCH-0119/0276 aufbauen.
- **eCH-0058 / 0108** — Rahmenstandards (Sendungs-Header, Unternehmensidentifikation),
  die eCH-0217 importiert.

- **EBICS** (Electronic Banking Internet Communication Standard), Protokollversion
  **H004** (EBICS 2.5) — der Bankkanal für den Abruf der camt.053-Auszüge. Kein
  eCH-Standard; Spezifikation und Schemas stammen von [www.ebics.org](https://www.ebics.org).

Spezifikationen und XSD-Schemas der eCH-Standards sind frei (ohne Mitgliedschaft) von
[www.ech.ch](https://www.ech.ch) beziehbar.

## XSD-Schemas

Die vollständigen Import-Hüllen von **eCH-0119** v4.0.0 (NP), **eCH-0276** v1.0.0
(JP) und **eCH-0217** v2.0.0 (MWST) liegen vendoriert in `schema/` und sind offline
validierbar; das eCH-0196-XSD (eSteuerauszug) liegt als Referenz daneben, die vier
offiziellen eCH-0217-Beispiel-XML ebenfalls (das Fetch-Skript validiert sie erneut). Neu beziehen / reproduzieren:

```bash
./scripts/fetch-schemas.sh
xmllint --nonet --noout --schema schema/eCH-0119-4-0-0.xsd <datei>.xml
```

Das Skript lädt von www.ech.ch und verdrahtet anschliessend die `schemaLocation`
lokal (`scripts/patch_schema_locations.py`), weil die eCH-Schemas per Namespace
ohne `schemaLocation` importieren. eCH-0119 importiert die **Framework-Varianten**
`eCH-0007-f`, `eCH-0011-f`, `eCH-0044-f`, `eCH-0046-f` sowie `eCH-0097`.

Die **EBICS-H004**-Schemas liegen getrennt in `schema/ebics/` (`ebics_H004.xsd` mit
seinen Includes, `ebics_signature.xsd`, `ebics_hev.xsd`, `xmldsig-core-schema.xsd`). Sie
referenzieren sich über relative `schemaLocation` und brauchen keinen Patch; das
Fetch-Skript fasst sie nicht an.

```bash
xmllint --nonet --noout --schema schema/ebics/ebics_H004.xsd <ebics-request>.xml
```

## Desktop-GUI (eframe, Win/Mac/Linux)

Ein natives Fenster: **UBS-Vermögensausweis (PDF) wählen → validierungsfähiges
eCH-0119-XML** erstellen und speichern (importierbar in die Steuersoftware).
Mit GitHub-Releases-Update-Check (Banner, wenn eine neuere Version vorliegt).

```bash
cargo run --features gui --bin taxtsueri-gui      # GUI starten (braucht Display + pdftotext)
cargo build --release --features gui --bin taxtsueri-gui
```

Das GUI ist **feature-gated** (`gui`), damit die CLI schlank bleibt (kein
eframe/reqwest im Standardbuild). Releases (`.github/workflows/release.yml`)
bauen das GUI bei einem `vX.Y.Z`-Tag für alle drei Plattformen; der In-App-
Updater (`src/update.rs`) findet die passenden Assets.

Datei-Dialoge: ein **rein in egui gezeichneter** Picker (`egui-file-dialog`) —
kein GTK, kein XDG-Portal, kein Hilfs-Thread. Dadurch braucht der Linux-Build
kein `libgtk-3-dev`, der Dialog sieht auf allen Plattformen gleich aus, und die
nativen Dialog-Crashes (GTK-Main-Loop-Reentrancy bzw. GTK-Thread-Unsicherheit
gegenüber der winit/X11-Eventloop) fallen ganz weg.

## Build & Run (CLI)

```bash
cargo run                          # liest data/input.json (oder schreibt Beispiel) → data/steuererklaerung-2025.xml
cargo run -- meine-daten.json      # eigene Eingabe verwenden
cargo run -- examples/input.sample.json                    # synthetische Vorlage
cargo run -- --from-ech0196 examples/ech0196.sample.xml     # Wertschriften aus eSteuerauszug
cargo run -- --from-pdf auszug.pdf                          # eCH-0196-XML aus PDF-Anhang
cargo run -- --from-vermoegensausweis depot.pdf            # Wertschriften aus UBS-Vermögensausweis-PDF
cargo run -- --barcode statement.xml                       # eCH-0196 → Barcode-Nutzlast (ZLIB) vorbereiten
cargo run -- --zh-barcode                                  # ZH-Steuererklärungs-Barcode (eCH-0119 v3 + zh:cantonExtension) → PDF417-Blatt
cargo run -- --package                                      # zusätzlich Einreichungs-Paket
cargo run -- --jp                                           # juristische Person (ywesee GmbH) → eCH-0276
cargo run -- --jp --package                                 # JP + Einreichungs-Paket
cargo run -- --from-mt940 auszug.mt940                      # MT940-Kontoauszug einlesen (Salden/Buchungen)
cargo run -- --from-camt kontoauszug.xml                    # camt.053-Kontoauszug (ISO 20022) einlesen — Nachfolger von MT940
cargo run -- --from-camt camt/                              # Verzeichnis mit camt.053-Dateien (täglich/monatlich, auch Unterordner) → je Konto aggregiert
cargo run -- --from-camt camt/ --konto CH9300762011623852957 # bei mehreren Konten im Verzeichnis: eines auswählen
cargo run --features ebics -- --ebics-init --dry-run         # EBICS: Schlüssel erzeugen, INI/HIA-Requests + INI-Brief schreiben, nichts senden
cargo run --features ebics -- --ebics-init                   # EBICS: INI + HIA an die Bank senden, INI-Brief → data/ebics-ini-brief.pdf
cargo run --features ebics -- --ebics-hpb                    # EBICS: Bankschlüssel abholen + gegen das Bankparameterdaten-Blatt prüfen
cargo run --features ebics -- --ebics-z53                    # EBICS: alle noch nicht abgeholten camt.053-Auszüge → camt/<IBAN>/
cargo run --features ebics -- --ebics-z53 --von 2026-01-01 --bis 2026-06-30   # EBICS: Auszüge eines Zeitraums
cargo run --features ebics -- --ebics-z54                    # EBICS: camt.054-Avise (Einzelzahlungen von Sammelbuchungen) → camt/<IBAN>/
cargo run --features ebics -- --ebics-haa                    # EBICS: für den Teilnehmer abrufbare Auftragsarten (HAA)
cargo run -- --from-mt940 konto.mt940 --from-vermoegensausweis depot.pdf  # kombiniert → eCH-0119 (MT940-Konto = Basis + Wertschriften)
cargo run -- --from-mt940 konto.mt940 --wertschriften 38628 # → data/Cash-Flow-Rechnung.pdf (Bilanz + ER, Entwurf z. Hd. Vermögensverwalter)
cargo run -- --mwst --periode S1/2026 --umsatz 123456.78 --activity-id 12345   # MWST-Abrechnung → eCH-0217 V2.0.0
cargo run -- --mwst --periode S1/2026 --umsatz 123456.78 --from-mt940 konto.mt940  # + Gegenprobe gegen den Kontoauszug
```

### eCH-0196-Barcode (`--barcode`) — Fundament

Bereitet die Nutzlast für das **2D-Barcode-Blatt** nach «eCH-0196 Beilage 2 –
Barcode Generierung» vor: der eSteuerauszug-XML wird **ZLIB-komprimiert** (Deflate,
beste Stufe), die **Barcode-ID** (Kap. 2.1) ermittelt und die dokumentierten
PDF417-Parameter angewandt (13 Spalten × 35 Zeilen, EC-Level 4, 6 Blöcke/Blatt).
Die Nutzlast wird als **PDF417 Structured Append** über ein oder mehrere Segmente
gerendert (→ `data/barcode-1.pbm`, `…-2.pbm`, …; Geometrie je 290×35 Module = exakt
die eCH-Spec). Encoder/Renderer in `src/pdf417/` (Byte-Compaction, Symbol-
Assemblierung, Macro-PDF417-Kontrollblock und Rendering eigener Code; `HL_TO_LL`-
Tabellen + Reed-Solomon aus der MIT-Crate `pdf417` vendoriert).

Das Ganze wird zu einem **A4-Barcode-Blatt-PDF** zusammengesetzt (`data/barcode-blatt.pdf`,
Querformat): die PDF417-Segmente (max. 6/Blatt) + der **CODE128C-Seitenbarcode**
(16-stellig, `src/code128.rs`), via `lopdf` als 1-Bit-ImageMask-XObjects (`src/sheet.rs`).

**Verifiziert per Round-Trip:** PDF417 (Einzel- **und** Mehrsegment) und CODE128C
werden im Test mit `rxing` (zxing-Port) dekodiert und stimmen 1:1 mit der Eingabe
überein. (`zbar` decodiert PDF417 nicht vollständig — daher rxing.)

Hinweis: Dies ist der **eCH-0196**-eSteuerauszug-Barcode (öffentlich spezifiziert).
Das ZH-*Steuererklärungs*-Barcode-Format ist separat und nur auf Anfrage beim
Steueramt erhältlich (siehe oben).

### Wertschriften aus dem Vermögensausweis-PDF (`--from-vermoegensausweis`)

Erstellt **direkt aus einem UBS-Vermögensausweis** (Portfolio-Auszug, Text-PDF)
das eCH-0119-Wertschriftenverzeichnis und damit ein **validiertes XML**: per
`pdftotext -layout` extrahiert, dann werden Anzahl, Bezeichnung, Valor/ISIN,
Währung, Domizilland und **Marktwert (= Steuerwert)** je Position gelesen. Für
CHF-Titel wird der Bruttoertrag (Kolonne A) aus Anzahl × Ausschüttung berechnet;
bei Fremdwährungstiteln bleibt der Ertrag offen (präzise via eCH-0196). Braucht
`pdftotext` (poppler-utils).

### MT940-Kontoauszug (`--from-mt940`)

Liest einen SWIFT-Kontoauszug (`:60F`/`:62F`-Salden, `:61:`/`:86:`-Buchungen),
**gruppiert die Buchungen heuristisch nach Kategorien** (Erlös, Daueraufträge,
Lastschriften, Steuern, Sozialversicherungen, Debitkarten-Spesen, Dividenden,
Bankspesen …) und gibt daraus eine **näherungsweise Erfolgsrechnung** (Cash-Basis:
Total Ertrag − Aufwand = Geldfluss-Saldo) sowie die **Bilanz-Position** «Flüssige
Mittel» (Schlusssaldo) aus. Voller Report inkl. Kategorien + Buchungen →
`data/mt940-summary.json`. Beträge in Rappen (kein Float).

Wichtig: Das ist **cash-basiert** — keine buchhalterisch exakte Erfolgsrechnung
(Abgrenzungen/RAG, Abschreibungen fehlen; MwSt./Timing in den Cash-Flüssen). Als
Gegenprobe: Eröffnung + Gutschriften − Belastungen = Schluss. Für steuerlich
kategorisierte Wertschriftendaten dient eCH-0196, nicht MT940.

### camt.053-Kontoauszug (`--from-camt`)

Liest einen **camt.053**-Kontoauszug (ISO 20022, XML) — den **modernen Nachfolger
von MT940** und das XML-Export-Format der UBS für Kontoauszüge. Unterstützt wird
**`camt.053.001.08`** nach den **Swiss Payment Standards** (Namespace
`urn:iso:std:iso:20022:tech:xsd:camt.053.001.08`). Gegenüber dem MT940-`:86:`-Freitext
liefert camt.053 **strukturierte Felder** (Gegenpartei `RltdPties`, Zahlungszweck
`RmtInf`, Buchungscode `BkTxCd`), was die automatische Kategorisierung (Dividenden,
Lohn, MWST/ESTV, Reisespesen) deutlich zuverlässiger macht.

`--from-camt <datei.xml>` liest eine Datei, `--from-camt <verzeichnis>` aggregiert
**beliebig viele** camt.053-Dateien (tägliche oder monatliche Auszüge, auch in
Unterordnern) zu einem Statement **je Konto** (Eröffnung aus der frühesten, Schluss aus
der spätesten Datei). Ausgabe wie bei `--from-mt940`: Kategorien,
Cash-Basis-Erfolgsrechnung und Bilanz-Position.

Auszüge verschiedener Konten werden nie vermischt. Enthält das Verzeichnis mehrere
Konten, listet taxtsueri sie mit Zeitraum und Anzahl Buchungen auf und verlangt
`--konto <IBAN>`. Gelesen werden die Versionen `camt.053.001.08` (E-Banking-Export)
und `camt.053.001.04` (so liefert die UBS über EBICS).

**Sammelbuchungen und camt.054:** Gesammelte Gutschriften (z. B. QR-Rechnungen) stehen im
camt.053 nur als eine Zeile mit dem Total (`NtryDtls/Btch`), ohne Zahler. Liegen im
Verzeichnis auch **camt.054**-Avise (per `--ebics-z54` abgeholt), erkennt `--from-camt` sie
und ersetzt jede Sammelbuchung durch ihre Einzelzahlungen — mit Zahler, QR-/Creditor-
Referenz und Betrag. Zugeordnet wird je Konto über die Nachrichten-ID (camt.053
`AddtlInfInd/MsgId` = camt.054 `GrpHdr/MsgId`) plus Betrag, ersatzweise über die
`AcctSvcrRef`; ersetzt wird nur, wenn die Einzelbeträge genau das Total ergeben.

### EBICS-Initialisierung (`--ebics-init`, Feature `ebics`)

Damit die camt.053-Auszüge nicht mehr von Hand aus dem E-Banking exportiert werden
müssen, spricht taxtsueri **EBICS** (Protokoll **H004** / EBICS 2.5) direkt mit der Bank
(z. B. UBS KeyPort). Dieser Schritt richtet den Teilnehmer ein:

1. `settings.json` → Block `ebics` mit den Angaben vom **Bankparameterdaten-Blatt**
   (`hostId`, `url`, `partnerId` = Kunden-ID, `userId` = Teilnehmer-ID, `userName`;
   optional `keyDir`). Vorlage: `settings.example.json`.
2. `--ebics-init` erzeugt drei RSA-2048-Schlüsselpaare — `A006` (elektronische
   Unterschrift), `X002` (Authentifikation), `E002` (Verschlüsselung) —, sendet `INI`
   und `HIA` und schreibt den **INI-Brief** nach `data/ebics-ini-brief.pdf` (eine Seite
   pro Schlüssel mit Exponent, Modulus und SHA-256-Hashwert).
3. Brief ausdrucken, rechtsgültig unterzeichnen, an die Bank senden. Nach deren Prüfung
   ist der Zugang freigeschaltet.

Die `ebics`-Schlüssel in `settings.json`:

| Schlüssel | Bedeutung |
|---|---|
| `hostId` | EBICS-Host-ID der Bank |
| `url` | EBICS-URL der Bank |
| `partnerId` | Kunden-ID |
| `userId` | Teilnehmer-ID |
| `userName` | Teilnehmername, erscheint im INI-Brief |
| `keyDir` | optional: Basisverzeichnis der privaten Schlüssel |
| `bankAuthHash` | SHA-256-Hashwert des Bankschlüssels X002 (Hex, Leerzeichen erlaubt) — für `--ebics-hpb` |
| `bankEncHash` | SHA-256-Hashwert des Bankschlüssels E002 — für `--ebics-hpb` |

Die privaten Schlüssel liegen **ausserhalb des Repos** unter
`~/.config/taxtsueri/ebics/<Host>-<Kunde>-<Teilnehmer>/` (PKCS#8-PEM, Modus 0600, ohne
Passwort) zusammen mit `state.json` und den gesendeten Requests/Antworten. Sie werden
**nie überschrieben**; ein von der Bank angenommener Schritt wird beim nächsten Aufruf
übersprungen, der Brief lässt sich also jederzeit neu erzeugen. `--dry-run` schreibt die
Requests nur nach `data/`. Die Requests validieren gegen die offiziellen EBICS-Schemas
in `schema/ebics/` (`cargo test --features ebics`).

### EBICS-Abruf der Kontoauszüge (`--ebics-hpb`, `--ebics-z53`, `--ebics-z54`, `--ebics-haa`)

Sobald die Bank den Zugang freigeschaltet hat:

- **`--ebics-hpb`** holt die öffentlichen **Bankschlüssel** (X002/E002) und übernimmt sie
  nur, wenn ihre SHA-256-Hashwerte mit `ebics.bankAuthHash` / `ebics.bankEncHash` aus
  `settings.json` übereinstimmen — das sind die Werte vom Bankparameterdaten-Blatt
  («Öffentliche EBICS-Bankschlüssel», H003/H004). Ohne diese Angaben oder bei Abweichung
  wird nichts gespeichert.
- **`--ebics-z53`** holt die **camt.053**-Auszüge (Auftragsart `Z53`) und entpackt das ZIP
  nach `camt/<IBAN>/` — je Konto ein Unterordner, die IBAN stammt aus dem Auszug selbst. Ohne Zeitraum kommen alle noch nicht abgeholten Auszüge, mit
  `--von`/`--bis` (JJJJ-MM-TT) ein bestimmter Zeitraum. Vorhandene Dateien werden nicht
  überschrieben. Fehlen die Bankschlüssel noch, läuft `HPB` automatisch vorweg. Danach
  wie gewohnt `cargo run -- --from-camt camt/ [--konto <IBAN>]`.
- **`--ebics-z54`** holt genauso die **camt.054**-Avise (Auftragsart `Z54`, gleiche Optionen)
  nach `camt/<IBAN>/`. Sie enthalten die Einzelzahlungen der Sammelbuchungen, die
  `--from-camt` dann anstelle der Sammelzeile auswertet (siehe oben). Liefert die Bank
  statt eines ZIPs eine einzelne XML-Datei, wird sie als `Z54_<Zeitstempel>.xml` abgelegt.
- **`--ebics-haa`** fragt mit der Auftragsart `HAA` ab, welche Abhol-Auftragsarten die Bank
  für diesen Teilnehmer freigeschaltet hat, und gibt die Liste aus (Rohantwort als `haa.xml`
  im Schlüsselverzeichnis). Bei der UBS sind das derzeit `HAC` (Statusberichte zu
  Zahlungsaufträgen), `PTK` (Protokoll), `Z53` (camt.053) und `Z54` (camt.054,
  Gutschrifts-/Belastungsanzeigen). **Wertschriften** (Depotauszug MT535/semt.002,
  eSteuerauszug eCH-0196) sind über EBICS nicht freigeschaltet — sie kommen weiterhin aus
  dem Vermögensausweis-PDF (`--from-vermoegensausweis`) bzw. dem eSteuerauszug
  (`--from-pdf` / `--from-ech0196`).
  Depotdaten gibt es bei der UBS über den separaten Dienst **UBS AssetLink** (auch für GmbH
  und Privatpersonen; Kanal EBICS oder SFTP-Pull, Formate SWIFT oder CSV; Vertrag nötig).
  Er hat eigene EBICS-Auftragsarten, u. a. `ZAH` (MT535, Depotauszug), `ZAN` (MT566,
  Corporate Actions), `ZAG` (MT515, Börsenabrechnungen), `ZAQ` (MT941) und `ZDF`
  (E-Dokumente als PDF/A); ein eCH-0196-eSteuerauszug ist nicht aufgeführt, der
  Steuerauszug käme allenfalls als PDF über `ZDF`. AssetLink braucht einen **eigenen
  EBICS-Teilnehmer** (nicht den KeyPort-Teilnehmer) und eine feste IP-Adresse und kostet
  laut UBS rund **USD 5'000 pro Jahr**. Noch nicht umgesetzt — der Download liefe über
  denselben generischen EBICS-Client, neu wäre ein MT535-Parser.

**Kosten:** Die EBICS-Schnittstelle **UBS KeyPort** selbst ist laut UBS KeyPort Support
**gebührenfrei** — keine Einrichtungs- oder Abrufgebühr, auch nicht für zusätzlich
angeschlossene Konten. Kostenpflichtig wäre nur AssetLink (Wertschriften, siehe oben).

Wie weit ein Zeitraum zurückreichen kann, bestimmt die Bank, nicht das Protokoll: Sie
liefert nur, was sie für den EBICS-Kanal bereithält — in der Regel erst ab der
Einrichtung des Vertrags und nur für eine begrenzte Aufbewahrungsdauer. Ältere Auszüge
kommen weiterhin aus dem E-Banking-Export.

Der Abruf läuft in drei Phasen (Initialisierung, Segmente, Quittung). **Positiv
quittiert** — und damit bei der Bank als abgeholt markiert — wird erst, wenn die Dateien
entschlüsselt und geschrieben sind; sonst geht eine negative Quittung zurück und die
Auszüge bleiben abholbar. Meldet die Bank «keine Daten» (`090005`), ist das kein Fehler.
Der jeweils letzte Request und die Antwort liegen zur Fehlersuche als
`last-request.xml` / `last-response.xml` im Schlüsselverzeichnis.

Jeder dieser Requests trägt eine **Authentifikationssignatur** (X002, XML-DSig über die
C14N-kanonisierten `authenticate="true"`-Elemente); die Auftragsdaten sind mit dem
E002-Schlüssel verschlüsselt (RSA + AES-128-CBC) und zlib-komprimiert. Die Signatur der
Bank auf den Antworten wird nicht geprüft — die Echtheit stützt sich auf TLS und die
geprüften Bankschlüssel.

### Juristische Personen (eCH-0276)

`--jp` erzeugt die Steuererklärung einer **juristischen Person** nach **eCH-0276**
(«E-Bilanz und E-Tax JP», offizieller eCH/SSK-Standard) und **validiert gegen
`schema/eCH-0276-1-0.xsd`**. Eingabe: `data/input-jp.json` (sonst eingebautes
ywesee-Beispiel). Abgebildet: Kopf/Sitz, Bilanz (Aktiven/Passiven/Eigenkapital),
Erfolgsrechnung, steuerliche Korrekturen, Gewinnverwendung und steuerbares
Eigenkapital — gespeist aus Steuererklärung (StA 500) **und** Jahresrechnung.

### MWST-Abrechnung (eCH-0217, `--mwst`)

`--mwst` erzeugt die **MWST-Abrechnung** nach **eCH-0217 V2.0.0** und validiert sie
gegen `schema/eCH-0217-2-0-0.xsd`. Hochladen im ESTV-Portal: *SuisseTax → MWST
abrechnen → Abrechnungsdaten importieren*. Das deklarierende Unternehmen und die
Steuerperiode erkennt das Portal automatisch aus der Datei.

```bash
cargo run -- --mwst --periode S1/2026 --umsatz 123456.78 \
             --activity-id 12345 --from-mt940 konto.mt940
```

Ausgabe im Aufbau des Papierformulars (Ziff. 200 / 289 / 299 / 3xx / 399 / 500),
danach die Gegenprobe gegen den Kontoauszug und `data/mwst-abrechnung-<von>-bis-<bis>.xml`.

**Periode** `--periode S1/2026` (Semester), `Q2/2026` (Quartal) oder
`2026-01-01:2026-06-30`. Ohne Angabe wird sie aus den `:60F:`/`:62F:`-Salden des
MT940 übernommen.

**Methode.** Die Abrechnungsmethode steckt im XML nicht in einem Flag, sondern im
Namen des `xs:choice`-Elements:

| Methode | Element | gültig |
|---|---|---|
| Saldo-/Pauschalsteuersatz | `simpleTaxRateMethod` | Abrechnungsperioden **ab 01.01.2025** |
| effektiv (`--effektiv`) | `effectiveReportingMethod` | immer |

Bei Saldosteuersatz verlangt der Standard seit 2025 eine **5-stellige `activityID`**
(Tätigkeitscode). Es dürfen nur **von der ESTV bewilligte** Codes übermittelt werden;
sie stehen in «MWST abrechnen» unter *Abrechnungsmodalitäten* bzw. auf den
Subformularen. taxtsueri rät sie **nicht** — ohne `--activity-id` (oder
`mwst.activityId` in `settings.json`) bricht der Lauf mit einem Hinweis ab. Ein nicht
bewilligter Code wird vom Portal mit *«Die übermittelten Tätigkeiten entsprechen nicht
der Bewilligung.»* zurückgewiesen. Für Umsätze aus Leistungen der Jahre 2023/2024, die
erst ab 2025 deklariert werden, gibt es die technischen Codes `T0001`–`T0020`
(in `model_mwst::TECHNICAL_ACTIVITY_IDS`).

**Mehrere Tätigkeiten oder Steuersätze.** Umfasst die Bewilligung mehr als eine
Tätigkeit, muss der Umsatz aufgeteilt werden — je eine Zeile `suppliesPerTaxRate`
pro Tätigkeit. Dafür `--position` mehrfach angeben (statt `--activity-id`):

```bash
cargo run -- --mwst --periode S1/2026 --umsatz 123456.78 \
  --position 12345:6.2:100000.00 \
  --position 54321:1.2:23456.78
```

Format `CODE:SATZ:UMSATZ` (Saldosteuersatz) bzw. `SATZ:UMSATZ` (effektive Methode).
Die Summe der Positionen muss Ziff. 299 ergeben, sonst bricht taxtsueri mit MWST-0005 ab.

**Vereinbart oder vereinnahmt.** `formOfReporting = 1` (vereinbart, Art. 39 Abs. 1
MWSTG) ist der gesetzliche Regelfall: massgebend ist das **Rechnungsdatum**, also der
Erlös aus der Buchhaltung — den gibt `--umsatz` vor. Mit `--vereinnahmt`
(`formOfReporting = 2`, nur mit Bewilligung nach Art. 39 Abs. 2) zählt der
**Zahlungseingang**; dann leitet taxtsueri Ziff. 200 direkt aus den Kundengutschriften
des MT940 ab.

**Gegenprobe.** Ein mitgegebenes `--from-mt940` wird immer ausgewertet:
Gutschriften total → abzüglich Dividenden/Zinsen (die als Ziff. 910
`otherFlowsOfFunds/donations` deklariert werden) → abzüglich
Wertschriftenabrechnungen → Kundenzahlungen (Ist). Die Differenz zum deklarierten
Soll ist die Debitorenverschiebung über den Stichtag. Jede nicht als Entgelt gezählte
Gutschrift wird einzeln aufgelistet, damit die Klassierung prüfbar bleibt.

**Steuerberechnung.** `payableTax` (Ziff. 500 bzw. 510 bei Guthaben) wird nach
eCH-0217 Kap. 6.2 berechnet — intern in Rappen bzw. Mikro-Rappen, damit wie in
Kap. 7.5 gefordert **kein Zwischenschritt gerundet** wird. Gerundet wird genau einmal
am Schluss, standardmässig **kaufmännisch auf Rappen** — so rechnet das ESTV-Portal
(am Abrechnungsbeleg S1/2026 verifiziert); die ebenfalls zulässige 5-Rappen-Variante
*zu Gunsten der steuerpflichtigen Unternehmung* (so die ESTV-Belege bis 2016)
`--fuenf-rappen` schaltet auf die 5-Rappen-Rundung um. Vor dem Schreiben
prüft taxtsueri zusätzlich die Plausibilisierung aus Kap. 7.5 (Ziff. 299 = Summe der
Leistungen, Fehlercode MWST-0005).

Identifizierende Angaben gehören in das gitignorierte `settings.json` — Vorlage:
`settings.example.json`:

| Schlüssel | Bedeutung |
|---|---|
| `uid` | MWST-Nummer, z. B. `"CHE-123.456.789 MWST"` (wird normalisiert) |
| `organisationName` | Firmenname wie bei der ESTV registriert |
| `activityId` | 5-stelliger bewilligter Tätigkeitscode |
| `taxRate` | Saldosteuersatz, z. B. `"6.2"` |
| `methode` | `"saldosteuersatz"` (Default) oder `"effektiv"` |
| `abrechnungsart` | `"vereinbart"` (Default) oder `"vereinnahmt"` |
| `manufacturer` | Hersteller in `sendingApplication`; ohne Angabe neutral `taxtsueri` |

Alle sind auch als CLI-Option überschreibbar (`--uid`, `--firma`, `--activity-id`,
`--satz`, `--effektiv`, `--vereinnahmt`).

### Eingabe (datengetrieben)

Die Steuererklärung wird aus einer **JSON-Eingabe** (`Document`) aufgebaut.
Reihenfolge: CLI-Argument → `data/input.json` → eingebauter Beispiel-Datensatz
(der beim ersten Lauf nach `data/input.json` geschrieben wird, danach editierbar).
`cargo run` serialisiert nach eCH-0119-XML und validiert direkt mit `xmllint`.

- `data/` enthält Personendaten (Eingabe, XML, Einreichungs-Paket) → gitignored.
- `examples/input.sample.json` und `examples/ech0196.sample.xml` sind
  **synthetische** Vorlagen (committet).

### eSteuerauszug (eCH-0196) aus PDF / XML

`--from-ech0196 <xml>` liest einen Bank-eSteuerauszug (eCH-0196 `taxStatement`)
und ersetzt damit das Wertschriftenverzeichnis. `--from-pdf <pdf>` extrahiert
zuvor das **eingebettete XML** aus dem PDF (`/EmbeddedFiles`). Reine *Scan*-PDFs
(wie die Barcode-Blätter im `pdf/`-Ordner) enthalten kein eingebettetes XML –
ihre Daten stecken in PDF417-Bildern und bräuchten einen Barcode-Bilddecoder
(nicht enthalten); das wird klar gemeldet.

### Einreichung (`--package`)

Schreibt `data/submission/` mit dem validierten `eCH-0119.xml`, SHA-256 und
einem Manifest. Der reale ZH-Kanal (Stand 2025): **ZHprivateTax** (Online-Portal,
AHV-Nr. + Zugangscode + starke Authentifizierung) bzw. das **2D-Barcode-Blatt**
der Steuersoftware – es gibt keine offene Upload-API für eCH-0119-XML.

### IDG-Zugangsgesuch als PDF (`examples/idg_brief.rs`)

Der **API-Beschrieb der Steuerbehörde** für NP/JP ist nicht öffentlich publiziert,
und der Zugang zur Schnittstellendokumentation wird an ein Onboarding gekoppelt
(Business-Plan, Timeline, B2B/B2C-Konzept, Firmenstruktur, Entscheidgremium). Für
diese Anforderungen ist **keine gesetzliche Grundlage** ersichtlich: Die elektronische
Einreichung stützt sich auf **§§ 109c/109d/133 StG** i. V. m. der **Verordnung
LS 631.121**, die weder ein Zulassungsverfahren für Drittsoftware noch die verlangten
Angaben kennt — für gewerbsmässige Vertreter hält **§ 12 Abs. 2** sogar ausdrücklich
fest, dass «keine weiteren Abklärungen» vorgenommen werden. Zugang zu amtlichen
Dokumenten steht ohnehin nach dem **Öffentlichkeitsprinzip** zu (Art. 17 KV ZH; §§ 20 ff. IDG).

Dieses eigenständige Beispiel erzeugt daraus ein **formelles Gesuch um Zugang zu
amtlichen Dokumenten** als zweiseitiges **PDF mit klickbaren Gesetzeslinks**:

```bash
cargo run --example idg_brief                 # → ~/idg-zugangsgesuch.pdf
cargo run --example idg_brief -- /pfad/x.pdf  # eigener Ausgabepfad
```

Rein mit `lopdf` gebaut (wie `src/pdf_report.rs`), zusätzlich mit **`/Link`-URI-
Annotationen**, eigenem Zeilenumbruch, Helvetica/Helvetica-Bold-Breitentabellen und
WinAnsi-Encoding (Umlaute, §, •, –). Der Brieftext enthält **nur Platzhalter** (keine
Personen-/Firmennamen).

### Rekurs D10/2026 und Recherche (`docs/rekurs/`, `examples/rekurs_findings.rs`)

Das Kantonale Steueramt hat den Zugang zum API-Beschrieb mit Verfügung vom
23. Oktober 2026 verweigert; der **Rekurs an die Finanzdirektion** liegt mit Beilagen
in `docs/rekurs/`. Dazu erzeugt `examples/rekurs_findings.rs` eine **Recherche-Notiz
als PDF** (alle Urteile und Quellen im Text verlinkt):

- Gegenstand: verlangt ist nur die **Spezifikation des Übertragungswegs** (Format, Protokoll,
  Endpunkte, Authentifizierungsablauf) — weder Steuerdaten noch Zugangsdaten; die Verordnung
  LS 631.121 verlangt selbst die Veröffentlichung der Zugangs- und Authentifizierungsvorgaben
  (§§ 4 Abs. 2, 5) und setzt auf Verschlüsselung (§ 3 Abs. 2), nicht auf Geheimhaltung des Verfahrens;
- Rechtsprechung zum Öffentlichkeitsprinzip bei IT-Dokumenten — Bundesgericht zum
  Kanton Zug (1C_136/2025 vom 2. Februar 2026: allgemein gehaltene Sicherheitsbegründung genügt nicht), BGE 142 II 313,
  BVGer A-4595/2020, VGr ZH VB.2019.00603 / VB.2021.00858 / VB.2024.00043, sowie die
  zu erwartenden Gegenargumente (VB.2022.00142, Steuergeheimnis);
- Vergleich mit **swissdamed** (Swissmedic) und **EUDAMED** (EU-Kommission), die ihre
  Machine-to-Machine-Schnittstellen (REST-/OpenAPI-Doku, XSD, Business Rules) für eine
  gesetzliche Registrierungspflicht **ohne Login veröffentlichen**;
- Rechtsvergleich (TA Paris 2016: Quellcode des Steuerrechners; Consiglio di Stato
  2270/2019), Argumentationskette und offene Punkte für die Replik.

```bash
cargo run --example rekurs_findings   # → docs/rekurs/Recherche_Rechtsprechung_API-Beschrieb_2026-10-30.pdf
```

Beide Beispiele teilen den PDF-Satz in `examples/common/linkpdf.rs`.

**Verfahrensstand:** Die Finanzdirektion hat den Eingang des Rekurses mit Verfügung
vom 28.10.2026 bestätigt (Referenz **2026-2345**) und dem Steueramt eine nicht erstreckbare
Frist von 30 Tagen für Stellungnahme und Akten gesetzt. Die Eingangsverfügung (Scan mit
OCR-Textebene) und die Zeitleiste stehen in [`docs/rekurs/`](docs/rekurs/README.md).
Auf die Stellungnahme des Steueramts vom 20.11.2026 antwortet die **Replik vom 26.11.2026**
(ebenfalls in `docs/rekurs/`): Das Steueramt räumt ein, die Onboarding-Voraussetzungen «für sich»
aufgestellt zu haben – die Verordnung LS 631.121 verlangt dagegen veröffentlichte
Zugangsvoraussetzungen (§§ 4 Abs. 2, 5) und beim Treuhänder-Register «keine weiteren Abklärungen»
(§ 12 Abs. 2); die angebliche Weigerung widerlegen die eigenen Akten (act. 11); Beilage 6 belegt die
eCH-0119-Validierung mit den synthetischen Beispieldaten.

## Stand

Das erzeugte XML **validiert gegen das offizielle eCH-0119-v4.0.0-XSD**
(`cargo run` ruft am Ende selbst `xmllint` auf; zusätzlich `cargo test`).
Der Beispieldatensatz (Steuererklärung 2025, Stadt Zürich / Gemeinde 261) deckt ab:
Kopf, Vertreter, Person 1 inkl. Postadresse + Zivilstand «getrennt», Kinder,
Einkünfte (Ziffern 100–199), Abzüge (220–299), Einkommensberechnung (310–398),
Vermögen (400–498), Wertschriftenverzeichnis mit Verrechnungssteueranspruch und
**DA-1-Positionen** (US-Titel, Kolonne B, Domizil «US») sowie das
Schuldenverzeichnis (`listOfLiabilities`).

### Konfession (`religion`) — recherchiert

Die publizierte **eCH-0011-Religionscodeliste** kennt nur `111`
(evangelisch-reformiert), `121` (römisch-katholisch), `122` (christkatholisch),
`211` (jüdisch) und `000` (Unbekannt) — **keinen** Code für «andere/
konfessionslos». Diese verifizierten Codes stehen als Konstanten bereit
(`model::religion`). Für Zeno («andere», kirchensteuerlich irrelevant) bleibt
`religion` daher bewusst leer.

### Offene Schritte

- Die DA-1-Quellensteueranrechnung selbst (beantragter Anrechnungsbetrag,
  zusätzlicher US-Rückbehalt) kennt eCH-0119 v4 nicht als strukturiertes Feld –
  sie liegt dem als `attachedFormDA1` gezählten PDF-Formular bei.
- PDF417-Barcode-**Bild**decoder für Scan-PDFs (heute: eingebettetes XML +
  JSON `Document`).
- Tatsächliche Übermittlung an ZHprivateTax (interaktives Portal, keine API).
- EBICS: `--ebics-init`, `--ebics-hpb`, `--ebics-z53`, `--ebics-z54` (auch mit `--von`/`--bis`) und
  `--ebics-haa` sind gegen eine echte Bank gelaufen. Nicht gezielt gegen eine echte Bank geprüft
  sind grosse, in mehrere Segmente geteilte Antworten; das decken nur die Tests mit der
  simulierten Bank ab. Bankgebühren stehen im camt.053 nur als monatliches Total («Balance of
  service prices») ohne Aufschlüsselung; eine Gebührenabrechnung (camt.086) bietet die UBS über
  EBICS nicht an.
- EBICS: Die Authentifikationssignatur der **Bank** auf den Antworten wird nicht
  geprüft; dafür fehlt ein allgemeiner XML-Kanonisierer (C14N).

## Lizenz

GPL-3.0-or-later.
