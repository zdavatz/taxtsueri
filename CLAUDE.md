# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

**taxtsueri** — generates an **eCH-0119**-conformant XML for electronically filing a
Zürich tax declaration (natural persons). Steuererklärung für die Stadt Zürich/"Tsüri".

License: GPL-3.0-or-later. Remote: https://github.com/zdavatz/taxtsueri.git

## Commands

```bash
cargo build                 # compile
cargo run                   # read data/input.json (or write the built-in example) → data/steuererklaerung-2025.xml, then validate
cargo run -- input.json     # use a specific JSON input
cargo run -- --from-ech0196 statement.xml   # replace securities list from an eCH-0196 eSteuerauszug
cargo run -- --from-pdf bank.pdf            # extract embedded eCH-0196 XML from a PDF, then as above
cargo run -- --package                      # also write data/submission/ (XML + SHA-256 manifest)
cargo run -- --jp                           # legal entity (juristische Person) → eCH-0276 XML, validated
cargo run -- --barcode statement.xml        # eCH-0196 → A4 barcode sheet PDF (data/barcode-blatt.pdf)
cargo run -- --zh-barcode                   # ZH-Steuererklärungs-Barcode: eCH-0119 v3 + zh:cantonExtension → data/zh-barcode-blatt.pdf
cargo run --features gui --bin taxtsueri-gui  # native desktop GUI (eframe): MT940 (Basis) + Vermögensausweis → eCH-0119 XML
cargo run -- --from-mt940 konto.mt940 --from-vermoegensausweis depot.pdf  # kombiniert → eCH-0119 (Konto = Basis)
cargo run -- --from-mt940 konto.mt940 --wertschriften 38628  # → data/Cash-Flow-Rechnung.pdf (Bilanz + ER, Entwurf)
cargo run -- --mwst --periode S1/2026 --umsatz 123456.78 --activity-id 12345  # MWST-Abrechnung → eCH-0217 V2.0.0
cargo run -- --mwst --periode S1/2026 --umsatz 123456.78 --from-mt940 konto.mt940  # + Gegenprobe Ist/Soll
cargo run -- --mwst --periode S1/2026 --umsatz 123456.78 --position 12345:6.2:100000.00 --position 54321:1.2:23456.78  # mehrere Tätigkeiten
cargo run --features ebics -- --ebics-init [--dry-run]  # EBICS H004: Schlüssel, INI + HIA an die Bank, INI-Brief → data/ebics-ini-brief.pdf
cargo run --features ebics -- --ebics-hpb   # EBICS: Bankschlüssel holen, gegen settings.json (bankAuthHash/bankEncHash) prüfen
cargo run --features ebics -- --ebics-z53 [--von JJJJ-MM-TT --bis JJJJ-MM-TT]  # EBICS: camt.053 (Z53) → camt/<IBAN>/
cargo run --features ebics -- --ebics-z54 [--von … --bis …]  # EBICS: camt.054-Avise (Z54, Einzelzahlungen von Sammelbuchungen) → camt/<IBAN>/
cargo run --features ebics -- --ebics-haa   # EBICS: abrufbare Auftragsarten (HAA) des Teilnehmers anzeigen
cargo run -- --from-camt camt/ [--konto IBAN]  # camt.053 auswerten (Datei oder Ordner inkl. Unterordner), je Konto getrennt; camt.054 im Ordner löst Sammelbuchungen auf
cargo run --example idg_brief  # IDG-Zugangsgesuch (Öffentlichkeitsprinzip) → ~/idg-zugangsgesuch.pdf (klickbare Gesetzeslinks)
cargo run --example rekurs_findings  # Recherche Rekurs D10/2026 (Urteile + swissdamed/EUDAMED-Vergleich, verlinkt) → docs/rekurs/
cargo test --features ebics # zusätzlich: EBICS-Requests gegen schema/ebics/ (H004-XSDs), Schlüsselablage, INI-Brief, HPB/Z53 gegen simulierte Bank
cargo test                  # run tests (incl. xmllint validation of NP eCH-0119 + JP eCH-0276 + MWST eCH-0217, eCH-0196 parse, PDF roundtrip, SHA-256)
```

The crate is a **library + two binaries**: `src/lib.rs` (engine, all modules) is used by the CLI
(`src/main.rs`) and the GUI (`src/bin/gui.rs`, behind `--features gui` so eframe/reqwest stay out of
the default build). `src/update.rs` is the GitHub-releases update check (repo `zdavatz/taxtsueri`);
`.github/workflows/release.yml` builds the GUI for the 3 platforms on a `vX.Y.Z` tag with asset names
matching `update::target_asset_suffix`.

**GUI file dialogs:** a **pure-egui** in-app picker (`egui-file-dialog`, optional, behind `gui`) — no
GTK, no XDG-portal, no helper thread. One `FileDialog` lives on `App`; the open/save buttons call
`select_file()`/`save_file()`, a `Pending` enum (`Open`/`Save`/`None`) records intent, and each frame
`file_dialog.update(ctx)` + `take_selected()` picks up the result. This deliberately replaced `rfd`: the
native GTK3 backend crashed on selection — run synchronously on the UI thread it hit GTK main-loop
reentrancy vs. the winit/x11 event loop; run off-thread it hit GTK thread-unsafety. The egui dialog
removes that whole crash class **and** the `libgtk-3-dev` Linux build/CI dependency, and looks identical
on all platforms.

**Logo:** `assets/logo.svg` (+ rendered `logo-{64,128,256,512,1024}.png` via `rsvg-convert`) — Zürich
arms (diagonal blue/white) with a document + barcode strip + green validation check. `feDropShadow` is
avoided (this librsvg drops the whole filtered group); shadows are manual offset shapes. The GUI embeds
`logo-256.png` (`include_bytes!`, decoded with the `image` crate) and shows it **top-right** as a
frameless `ImageButton` that opens `mailto:zdavatz@ywesee.com` (same pattern as movement_logger_desktop);
it's also the OS window icon via `viewport.with_icon`. Not shown in the README.

```bash

./scripts/fetch-schemas.sh  # (re)download the eCH-0119 XSD set into schema/ + wire it for offline use
xmllint --nonet --noout --schema schema/eCH-0119-4-0-0.xsd <file>.xml   # validate against eCH-0119
```

Rust toolchain: edition 2021, rustc/cargo 1.93.

## Architecture

A small serde + `quick-xml` pipeline that turns a JSON `Document` into eCH-0119 XML
that **validates against the official XSD**. Three modules:

- **`src/model.rs`** — the eCH-0119 v4.0.0 model, built directly from
  `schema/eCH-0119-4-0-0.xsd`: `Message[@minorVersion]` → `Header` + `Content` →
  `MainForm` (`representativePerson`, `personDataPartner1`, `childData*`, `revenue`,
  `deduction`, `revenueCalculation`, `asset`) + `ListOfSecurities` + `ListOfLiabilities`.
  Every struct derives `Serialize + Deserialize + Default` with `#[serde(default)]` so
  it round-trips to JSON; **only `Message` is Serialize-only** (it holds the XML
  `xmlns:` plumbing). `Document { header, content }` is the JSON I/O wrapper;
  `Document::into_message()` wraps it for XML. `TaxAmount` = cantonal/federal split
  (`taxAmountType`); `PartnerAmount`/`FiscalValue` are the other recurring shapes.
- **`src/dataset.rs`** — `example() -> Document`, the concrete data (taxpayer Zeno
  Davatz, 2025, Stadt Zürich / municipality 261) from the PDFs.
- **`src/ech0196.rs`** — minimal serde reader for an **eCH-0196** «eSteuerauszug»
  (`taxStatement` → `listOfSecurities` → `depot` → `security`); `list_of_securities_from_xml`
  maps it into our `ListOfSecurities`. CHF rounded to integers; withholding keeps 2 decimals.
- **`src/pdf.rs`** — extracts embedded files (PDF `/Names/EmbeddedFiles` name tree) via
  `lopdf`; `extract_embedded_xml` returns XML attachments. Scans (our `pdf/` samples) have
  none — that's reported, not faked.
- **`src/barcode.rs`** — eCH-0196 **2D-barcode** payload prep (eCH-0196 Beilage 2): ZLIB/Deflate
  best-compression of the XML + barcode ID (ch. 2.1) + the documented PDF417 params (13 cols × 35
  rows, EC level 4, 6 blocks/sheet). `--barcode` reports, writes the zlib payload, and renders the
  PDF417 symbol when it fits one symbol.
- **`src/pdf417/`** — PDF417 encoder/renderer: `mod.rs` (byte compaction, symbol assembly, render to
  module grid, PBM) is own code; `tables.rs` (`HL_TO_LL` patterns) + `ecc.rs` (Reed-Solomon GF(929))
  are **vendored from the MIT crate `pdf417`** (the crate itself needs nightly via one now-stable
  `#![feature(const_mut_refs)]`; only the dep-free data/RS files are vendored). 13×35 renders to the
  spec-exact 290×35 module geometry. `build_symbols` does **Structured Append** (Macro-PDF417,
  multi-segment) — `--barcode` renders all segments. **Round-trip verified**: `rxing` (zxing port,
  dev-dependency) decodes the rendered single- and multi-segment symbols back to the payload in tests
  (zbar's PDF417 is incomplete).
- **`src/code128.rs`** — CODE128C page barcode (16-digit eCH page code) via the `barcoders` crate;
  rxing-verified round-trip.
- **`src/sheet.rs`** — composes the A4 **barcode sheet PDF** (`data/barcode-blatt.pdf`, landscape) via
  `lopdf`: PDF417 segments (≤6/sheet) + CODE128C as 1-bit ImageMask XObjects. `--barcode` produces it.
  This completes the eCH-0196 barcode sheet; the ZH *tax-declaration* barcode format is separate (gated).
- **`src/vermoegensausweis.rs`** — parser for a UBS **Vermögensausweis** (portfolio statement,
  text PDF via `pdftotext -layout`): extracts positions (quantity, name, Valor/ISIN, currency,
  country, market value = tax value, dividend) → `SecurityEntry`. `--from-vermoegensausweis`
  builds the eCH-0119 securities list directly from the PDF (tax values exact; CHF gross income
  computed, foreign gross left to eCH-0196).
- **`src/mt940.rs`** — SWIFT MT940 bank-statement reader (`:60F`/`:62F` balances, `:61:`/`:86:`
  transactions, `booking_type` from the `:61:` narrative); amounts in Rappen (i64). `category()`
  groups transactions heuristically and `is_income()` splits Ertrag (credits) from Aufwand (debits);
  `--from-mt940` **alone** prints categories + a cash-basis Erfolgsrechnung + the Bilanz cash position
  and writes `data/mt940-summary.json`. **`account_security_entry()`** turns the statement into a *Konto*
  `SecurityEntry` — closing balance (`:62F:`) → `taxValueEndOfYear`, the **interest** credits recognised
  via `category()` → `grossRevenueA` (the only taxable Ertrag; salary/other credits and all expenses stay
  out, being already in the balance / private). Combined with `--from-vermoegensausweis`, MT940 is the
  **base** of the declaration (account first) and the Vermögensausweis securities are appended into one
  `listOfSecurities` (totals via `vermoegensausweis::build_list_of_securities`). The GUI offers both
  pickers and produces the combined eCH-0119 XML.
  `category()` also maps debits content-first to the real ER accounts (Lohnaufwand, Sozialversicherungs-
  aufwand, Raumaufwand, Steuern/MWST (ESTV) vs. Steuern (Kanton/Gemeinde), Reisespesen) before the
  payment-method fallbacks. **`pseudo_statements()`** builds a **Cash-Flow-Rechnung** (draft for the
  Vermögensverwalter): a cash-basis Erfolgsrechnung (Ertrag/Aufwand per category, with per-Ertrag review
  notes) + the derivable Bilanz part (bank line + Wertschriften from the Vermögensausweis). MWST is **not**
  netted from revenue — the bank shows both sides, so it is already captured as the ESTV payment on the
  expense side (netting would double-count); the gap to the accrual Jahresgewinn is accruals, not MWST.
- **`src/pdf_report.rs`** — renders the Cash-Flow-Rechnung as a two-page PDF (`data/Cash-Flow-Rechnung.pdf`:
  S.1 Bilanz, S.2 Erfolgsrechnung) — Helvetica/WinAnsi via `lopdf`, right-aligned amounts. Also written as
  `data/Cash-Flow-Rechnung.md`. The GUI saves it via the "Cash-Flow-Rechnung (PDF)" button.
  `--from-mt940 [--wertschriften <CHF>]` produces it; `--wertschriften` supplies the securities value for the
  Bilanz when no Vermögensausweis is given (e.g. from the Jahresrechnung).
- **`src/model_mwst.rs` / `src/mwst.rs`** — the **MWST-Abrechnung** per **eCH-0217
  «Spezifikation E-MWST» V2.0.0** (the *only* format ESTV SuisseTax still accepts for
  «Abrechnungsdaten importieren»; older versions are rejected). Built from
  `schema/eCH-0217-2-0-0.xsd` + the four official examples: `VATDeclaration` →
  `generalInformation` + `turnoverComputation` + an `xs:choice` of method + `payableTax`
  + optional `otherFlowsOfFunds`. Every element is prefixed `eCH-0217:` **except** the
  children of `sendingApplication`, which live in `eCH-0058:` (its type is defined there —
  the same cross-schema rule as in `model.rs`). Two branches are modelled:
  `effectiveReportingMethod` and `simpleTaxRateMethod` (Saldo-/Pauschalsteuersatz, **periods
  from 01.01.2025**, needs the 5-char `activityID`); `netTaxRateMethod`/`flatTaxRateMethod`
  only apply up to 31.12.2024 and are not emitted. `Amount` is Rappen (`i64`) and `Percent`
  hundredths of a percent, so nothing floats. **`payableTax` is summed in micro-Rappen and
  rounded exactly once** — ch. 7.5 forbids rounding intermediate steps (error MWST-0006);
  ch. 7.5 allows either commercial rounding to Rappen or 5-Rappen rounding in the
  taxpayer's favour — the default is **commercial**, matching what the ESTV portal computes
  (verified against a filed S1/2026 statement); `--fuenf-rappen` selects the other. `Document::validate()` checks the XSD facets plus
  ch. 7.5's «Ziff. 299 == Σ Leistungen» rule (MWST-0005) before xmllint ever runs.
  `mwst.rs` turns MT940 credits into VAT figures: `classify_credit` splits customer
  payments (Ziff. 200) from dividends/interest (Ziff. 910, `otherFlowsOfFunds/donations`)
  and securities settlements, using the `:61:` transaction code (`NDIV`/`NSEC`) before the
  `mt940::category` heuristic. `--mwst` prints the declaration in the shape of the paper
  form, reconciles Soll/Ist against the statement, lists every non-turnover credit for
  review, writes `data/mwst-abrechnung-<von>-bis-<bis>.xml` and validates it.
  There is **no guessing of the `activityID`** — without it the run fails and says where to
  get it (ESTV «MWST abrechnen» → «Abrechnungsmodalitäten»); an unapproved code is rejected
  by the portal with «Die übermittelten Tätigkeiten entsprechen nicht der Bewilligung.».
  When the approval covers **several** activities the turnover has to be split across one
  `suppliesPerTaxRate` row each — `mwst::Position` / repeated `--position CODE:SATZ:UMSATZ`
  (`SATZ:UMSATZ` for the effective method); their sum must equal Ziff. 299 or MWST-0005 fires.
- **`src/ebics.rs` / `src/ebics_brief.rs`** (Feature `ebics`: `rsa`, `sha2`, `base64`, `rand`,
  `reqwest`) — **EBICS**-Client, Protokoll **H004**, um camt.053 (`Z53`) direkt bei der Bank zu holen.
  Bisher die **Initialisierung**: `Keys::load_or_generate` (drei RSA-2048-Paare A006/X002/E002 als
  PKCS#8-PEM, 0600, in `~/.config/taxtsueri/ebics/<Host>-<Kunde>-<Teilnehmer>/` + `state.json`;
  **überschreibt nie** — nach angenommenem `INI` kann nur die Bank zurücksetzen, ein unvollständiger
  Satz ist ein Fehler), `ini_request`/`hia_request` (`ebicsUnsecuredRequest`, Auftragsdaten zlib +
  base64, als Strings gebaut statt via serde), `Response` (technischer + fachlicher Returncode müssen
  `000000` sein) und `public_key_hash` — SHA-256 über «Exponent, Leerzeichen, Modulus» in Kleinbuchstaben-
  Hex ohne führende Nullen; derselbe Wert steht im INI-Brief und für die Bankschlüssel auf dem
  Bankparameterdaten-Blatt. `ebics_brief::ini_brief_pdf` rendert den dreiseitigen INI-Brief via `lopdf`.
  `INI` trägt `SignaturePubKeyOrderData` (Namespace `http://www.ebics.org/S001`), `HIA`
  `HIARequestOrderData` (`urn:org:ebics:H004`). Bankparameter kommen aus dem `ebics`-Block von
  `settings.json`.
- **`src/ebics_download.rs`** (Feature `ebics`, zusätzlich `aes`, `cbc`, `zip`) — die **signierten**
  Abholaufträge: `HPB` (`ebicsNoPubKeyDigestsRequest`) und der dreiphasige Download (`ebicsRequest`:
  Initialisation → Transfer je Segment → Receipt) für `Z53`. **Authentifikationssignatur:** SHA-256
  über die C14N-Form aller `authenticate="true"`-Elemente (Header, beim Quittieren auch
  `TransferReceipt`), darüber RSA-PKCS#1-v1.5/SHA-256 mit dem X002-Schlüssel über das kanonisierte
  `ds:SignedInfo`. Es gibt **keinen allgemeinen Kanonisierer**: die signierten Teile werden von
  vornherein kanonisch geschrieben — keine Leerzeichen zwischen Elementen, `<a></a>` statt `<a/>`,
  Attribute alphabetisch (`Algorithm` vor `Version`), Text-Escaping nur `& < >` — und
  `canonical_authenticated` ergänzt bloss die von der Wurzel geerbten `xmlns`/`xmlns:ds`. **Wer hier
  ein Element ändert, muss diese Regeln einhalten**, sonst lehnt die Bank mit `061001` ab; das wurde
  einmalig gegen den C14N-Kanonisierer des JDK (Santuario) gegengeprüft, die Tests im Repo prüfen nur
  XSD-Konformität und den Ablauf. **Auftragsdaten** (`decrypt_order_data`): RSA-PKCS#1-v1.5 entschlüsselt
  den Transaktionsschlüssel, AES-128-CBC mit Null-IV die Daten, letztes Byte = Padding-Länge, dann zlib.
  Segmentiert wird der **base64-Text** — erst alle Segmente verketten, dann dekodieren. `download`
  quittiert erst **positiv**, wenn der `handle`-Callback (`extract_statements`: Entpacken nach
  `camt/<IBAN>/`, IBAN via `camt053::parse` aus dem Auszug, unlesbare Dateien bleiben im
  Zielverzeichnis) `Ok` liefert; `090005`
  (keine Daten) ergibt `Ok(None)`. `BankKeys` (aus `HPBResponseOrderData`, als `bank.json` neben den
  eigenen Schlüsseln) werden nur nach `verify` gegen `ebics.bankAuthHash`/`bankEncHash` gespeichert;
  ihre Hashwerte gehen als `BankPubKeyDigests` in jeden Download. Die Signatur der **Bank** auf den
  Antworten wird nicht geprüft (TLS + geprüfte Bankschlüssel). Der Transport ist eine Closure
  (`&mut dyn FnMut(&str) -> Result<String, String>`), damit `tests/ebics.rs` eine Bank simulieren kann.
- **`src/camt053.rs`** — camt.053-Reader (ISO 20022) auf die `mt940::Statement`-Struktur. Liest
  `camt.053.001.08` (E-Banking-Export) **und** `.001.04` (so liefert die UBS über EBICS) — der
  Namespace wird nicht geprüft. **Konten werden nie vermischt:** `parse_by_account` liefert je IBAN
  eine aggregierte `Statement`; `parse_many` ist nur für **ein** Konto und gibt bei gemischten Dateien
  einen Fehler zurück. `--from-camt <ordner>` liest rekursiv und verlangt bei mehreren Konten
  `--konto <IBAN>`, weil `report_statement` feste Ausgabedateien schreibt
  (`data/mt940-summary.json`, `data/Cash-Flow-Rechnung.{md,pdf}`) — jeder Lauf überschreibt sie.
  Parteien gibt es in zwei Formen: `Dbtr/Pty/Nm` (`.001.08`) und `Dbtr/Nm` direkt (`.001.04`);
  `Party::name` liest beide, mit `PstlAdr/AdrLine` als Ersatz für den Namen.
- **`src/camt054.rs`** — camt.054-Reader (`BkToCstmrDbtCdtNtfctn`, per `Z54`), nutzt die
  `pub(crate)`-Strukturen aus `camt053.rs` (`Ntry`, `TxDtls`, `tx_from`). `BatchDetails` sammelt die
  Einzelzahlungen je Konto unter zwei Schlüsseln — `GrpHdr/MsgId` + Betrag + Richtung (camt.053
  verweist mit `AddtlInfInd/MsgId` darauf) und die `AcctSvcrRef` der Buchung — und
  `camt053::parse_with`/`parse_by_account_with` ersetzen eine `Btch`-Buchung nur, wenn die Summe
  der Einzelbeträge genau ihr Total ergibt. `--from-camt` trennt camt.054-Dateien (`is_notification`)
  von den Auszügen. Bei der UBS stimmen beide Schlüssel überein (live geprüft).
- **`src/model_jp.rs` / `src/dataset_jp.rs`** — **juristische Personen** per **eCH-0276**
  «E-Bilanz und E-Tax JP» (built from `schema/eCH-0276-1-0.xsd` + `eCH-0276-beispiel.xml`):
  root `eBalanceSheetETaxLegalEntity` → `header`(title) + `content` (assets, equityAndLiabilities,
  incomeStatement, fiscalCorrections, profitAppropriation, taxableEquityAfterProfitAppropriation).
  Every element is prefixed `eCH-0276:`; amounts are `xs:long` (whole CHF). `dataset_jp::example()`
  is ywesee GmbH from the StA-500 + Jahresrechnung PDFs. `--jp` validates against the eCH-0276 XSD.
- **`src/model_zh.rs`** — the **ZH tax-declaration barcode** (the `.ptax20` 2D-barcode the official
  «Private Tax» software prints). It is **eCH-0119 v3** — `ssk:`-prefixed (NOT the default-namespace v4
  of `model.rs`), `minorVersion="3"` — plus a **ZH `cantonExtension`** in namespace
  `http://www.zh.ch/xmlns/zh-taxdeclaration-it/ech3-0/6`, ZLIB-deflated into PDF417. Reverse-engineered
  from the decoded real sample `tests/fixtures/zh-barcode-sample.xml` (no public ZH XSD exists). The
  `header.cantonExtension` is **optional**: `cantonExtension` is `processContents="strict"`, so only the
  extension-free **core** validates against `schema/eCH-0119-2015-3-0.xsd` (test
  `zh_v3_core_validates_against_ech0119_v3`); the `zh:` part (`headerExtension` → `hiddenData`,
  `approvalReceipt`, `sourceSystem`, `documentList`) is only checked structurally vs. the sample.
  `ZhMessage::from_document` builds the core from our v4 `Document`; `from_document_with_data` adds the
  extension with the computed tax values supplied as `ZhBarcodeData` (approach "b" — values taken from the
  ZHprivateTax calculation, not computed by us). `--zh-barcode` renders the PDF417 sheet; an rxing
  round-trip test proves the rendered symbols deflate-decode back to the exact v3 XML. **No other open
  project does this** (centjes/others stop at eCH-0119 v4 core or eCH-0196 securities).
- **`src/submit.rs`** — `write_package`/`write_package_jp` emit `data/submission[-jp]/` (XML + MANIFEST
  with a dependency-free SHA-256 and the real ZH channel guidance: ZHprivateTax / ZHCorporateTax / barcode).
- **`src/main.rs`** — CLI: resolves input (arg → `data/input.json` → built-in example),
  optionally replaces securities from eCH-0196 (`--from-ech0196` / `--from-pdf`), serializes
  to `data/steuererklaerung-2025.xml`, runs `xmllint`, and with `--package` writes the bundle.

`model::religion` holds the verified eCH-0011 confession codes (111/121/122/211/000); the
published catalog has **no** code for «andere/konfessionslos», so that case stays empty.

`src/settings.rs` loads `settings.json` (gitignored) for identifiers that must **not** live in
code — the NP `vn` (AHVN13, applied in the NP flow), the JP `uid`/`registerNumber` (applied in
`run_jp`) and the `mwst` block (`uid`, `organisationName`, `activityId`, `taxRate`, `methode`,
`abrechnungsart` — «vereinbart»/«vereinnahmt», i.e. `formOfReporting` 1/2 — and `manufacturer`,
which fills `sendingApplication` and defaults to a neutral "taxtsueri" so no company name sits in
the code), plus the `ebics` block (`hostId`, `url`, `partnerId`, `userId`, `userName`, optional
`keyDir`, and `bankAuthHash`/`bankEncHash` — the bank key hashes from the Bankparameterdaten-Blatt
that `--ebics-hpb` verifies against). `dataset.rs` holds only placeholders. A committed `settings.example.json`
documents the format.

`examples/input.sample.json` (synthetic JSON input) and `examples/ech0196.sample.xml`
(synthetic eSteuerauszug) are committed; `tests/validation.rs` validates the example dataset
and the sample input against the XSD via xmllint.

`examples/idg_brief.rs` is a **standalone `lopdf` example** (no new deps, not part of the
lib/CLI): it renders a formal **IDG access request** — *Gesuch um Zugang zu amtlichen Dokumenten*
(Öffentlichkeitsprinzip, Art. 17 KV ZH; §§ 20 ff. IDG) — as a two-page PDF with **clickable
`/Link` URI annotations** on the legal sources. Own line-breaker + Helvetica/Helvetica-Bold AFM
width tables + WinAnsi encoding (Umlaute, §, •, –). Background: the tax authority's API description
for NP/JP is not publicly published and access to the interface doc is coupled to an onboarding
review; the e-filing legal basis is §§ 109c/109d/133 StG + Verordnung LS 631.121, which knows
**neither** a Zulassungsverfahren for third-party software **nor** the demanded business-plan/
timeline/structure — for commercial representatives § 12 Abs. 2 even states «keine weiteren
Abklärungen» are made. The letter body is **placeholder-only** (no personal/company names), so it
is safe to commit; `cargo run --example idg_brief [-- out.pdf]` writes `~/idg-zugangsgesuch.pdf`.

The PDF typesetting (line breaker, AFM widths, WinAnsi, `/Link` annotations, `save`) lives in
`examples/common/linkpdf.rs`, pulled into each example via `#[path]` (a directory without `main.rs`
is not an example target). `examples/rekurs_findings.rs` uses it for the **Rekurs D10/2026 research
note** — case law on access to IT documentation (BGer 1C_136/2025 Zug, BGE 142 II 313, VGr ZH IDG cases,
TA Paris 2016, CdS 2270/2019) and the swissdamed/EUDAMED comparison (public M2M API docs) — with
every decision linked; it writes `docs/rekurs/Recherche_Rechtsprechung_API-Beschrieb_2026-10-30.pdf`
(public sources only; `*.pdf` is gitignored, so add it with `git add -f`).

**`docs/rekurs/`** — the IDG request was refused (Steueramt, D10/2026, 23.10.2026); the appeal runs at
the Finanzdirektion under **Referenz 2026-2345**. The folder holds the published Rekurs PDF (with
Beilagen), the research note above, the Finanzdirektion's Eingangsverfügung of 28.10.2026 (phone scan, OCR text layer added via
`ocrmypdf -l deu --rotate-pages --deskew`) and `docs/rekurs/README.md` with the procedural timeline —
update that table when new rulings arrive. These PDFs are **deliberately public** (owner's decision) and
are force-added (`git add -f`) because `*.pdf` is ignored; nothing else from `pdf/` goes there.
The **Replik of 26.11.2026** (with Beilage 6, an eCH-0119 validation proof built from the synthetic
`examples/input.sample.json`) is published there too. The Steueramt's Stellungnahme (20.11.2026), the
Finanzdirektion's Verfügung of 25.11.2026 and the Verfahrensakten act. 1–11 stay **private** in `pdf/`
(OCR'd) unless the owner decides otherwise — publish each document only on explicit request. Generating a
sample via `cargo run -- examples/input.sample.json` overwrites `data/steuererklaerung-2025.xml` (real
data): back it up first. «Im Doppel» applied only to the Rekurs (Rechtsmittelbelehrung), not to later
submissions.

### Namespaces — the rule that makes it validate

eCH-0119 is the instance's **default namespace** (unprefixed). A complexType's local
elements live in the namespace of the schema that *defines* it, so only cross-schema
subtrees carry a prefix: `childData/personIdentification` → `eCH-0044f`,
`taxMunicipality` → `eCH-0007f`, `uid` → `eCH-0097`. `dateOfBirth` is
`datePartiallyKnownType` whose child `yearMonthDay` is always `eCH-0044f`. The address
chain crosses three namespaces: the `addressInformation` element is eCH-0119, then
`eCH-0046f:postalAddress` → `eCH-0010f:addressInformation` → street/town/swissZipCode/
`eCH-0010f:country`. `maritalStatusTax` → `eCH-0011f` (status "2" + `separationData`
encodes «getrennt»). Prefixes are emitted via `#[serde(rename = "prefix:local")]`; all
`xmlns:` decls (eCH-0044f/0007f/0097/0046f/0010f/0011f) sit on `Message`.

DA-1 (foreign withholding) has no dedicated form in eCH-0119 v4 — foreign holdings are
`securityEntry`s with `countryOfDepositaryBank` + `grossRevenueB` (column B), plus
`attachedFormDA1` and the `subtotalGrossRevenueB`/`totalGrossRevenue` totals on
`listOfSecurities`.

### How to extend the model — CRITICAL: order + format

- **Field order MUST match the `xs:sequence`** of the type in the XSD, or validation
  fails. When adding a field, open `schema/eCH-0119-4-0-0.xsd`, find the type, and
  insert the field at the right position. We model only the elements we emit, but
  they must stay in schema order.
- Watch simple-type **facets**: e.g. `phoneNumber` is `\d{10,20}` (digits only, no
  spaces); `bankName`/`accountOwner` ≤ 24 chars; `vn` ∈ 7560000000001..7569999999999.
- `cantonExtension` is omitted in the **v4** model (`model.rs`); it uses `xs:any
  processContents="strict"`. The **v3** ZH-barcode model (`model_zh.rs`) is the one place that *fills* it
  (the `zh:` extension) — and only there, because doing so makes the doc non-validatable against the core
  XSD (see that module).
- After any change: `cargo run` (self-validates) and `cargo test` (the
  `tests/validation.rs` integration test re-runs xmllint).

## Schemas (`schema/`)

The full eCH-0119 v4.0.0 import closure (13 XSDs) is vendored here and validates
offline, as do eCH-0276 (JP) and **eCH-0217 V2.0.0** (MWST, with its `eCH-0058`/`eCH-0108`
imports and the four official example XMLs, which the fetch script re-validates). `scripts/fetch-schemas.sh` re-downloads them from www.ech.ch;
`scripts/patch_schema_locations.py` then rewrites every `<xs:import>` to point at the
sibling local file (the eCH schemas import by namespace with no `schemaLocation`, so
libxml2 can't resolve them otherwise). The patch is idempotent and part of the fetch
script — re-run the fetch script rather than editing XSDs by hand.

`schema/ebics/` holds the **EBICS H004** schema set (`ebics_H004.xsd` + includes, `ebics_signature.xsd`,
`ebics_hev.xsd`, `xmldsig-core-schema.xsd`). These are **not** eCH schemas: they are not fetched by
`fetch-schemas.sh` and need no location patch (they use relative `schemaLocation`). They were taken from
the test fixtures of the open-source `node-ebics-client`, because ebics.org does not serve them under a
stable URL. `tests/ebics.rs` validates every EBICS request against them.

**EBICS status:** `--ebics-init`, `--ebics-hpb`, `--ebics-z53`, `--ebics-z54` (also with `--von`/`--bis`) and
`--ebics-haa` have all run successfully against a real bank — so the hand-written canonical form of the
authentication signature, the date-range `StandardOrderParams` and the E002 decryption are confirmed in
practice. Still verified only against the simulated bank in `tests/ebics.rs`: large multi-segment responses.
Bank fees appear in camt.053 only as a monthly total («Balance of service prices», `Y92`, `ACMT/MDOP/FEES`)
without breakdown; no camt.054 advice and no fee order type (camt.086) is offered. How far back a
date range reaches is the bank's decision (typically only from contract setup, limited retention).
`--ebics-haa` (`ebics_cli::haa` in `src/main.rs`) reuses the generic `ebics_download::download` with order
type `HAA` (no ZIP — the order data is `HAAResponseOrderData` XML, saved as `haa.xml` in the key dir).
At UBS the subscriber currently has **HAC, PTK, Z53, Z54** — no securities order type (no MT535/semt.002,
no eCH-0196), so Wertschriften still come from the Vermögensausweis PDF / eSteuerauszug.
Securities data at UBS is a separate contract, **UBS AssetLink** (EBICS or SFTP pull, SWIFT or CSV,
available to GmbH and private clients) with its own order types — `ZAH` (AI535 = MT535 statement of
holdings), `ZAN` (MT566 corporate actions), `ZAG` (MT515), `ZAQ` (MT941), `ZDF` (PDF/A e-documents);
no eCH-0196 listed (the tax statement would at best come as PDF via `ZDF`). AssetLink needs its **own EBICS
subscriber** (not the KeyPort one) plus a fixed IP and costs about **USD 5'000/year** per UBS. Requested by the
owner (Nov 2026), on hold until costs are settled; not implemented — would reuse `ebics_download::download`
and need an MT535 parser. **UBS KeyPort (EBICS) itself is free of charge** (confirmed by UBS KeyPort Support,
27.11.2026): no setup, recurring or per-download fee, nor for additionally attached accounts. `Z54`
(camt.054) is implemented as `ebics_cli::fetch_camt("Z54", …)` (shared with Z53); camt.053 batch
credits (`NtryDtls/Btch`, e.g. QR reference) carry no payer — `--from-camt` resolves them from the
camt.054 files in the same folder (see `src/camt054.rs`). `extract_statements_or_xml` also accepts a
plain XML reply instead of a ZIP. Note for camt parsing: UBS e-banking
credits (`Z46`) put the payer in `Dbtr/PstlAdr/AdrLine`, not `Dbtr/Nm` (`src/camt053.rs` handles both).

**Test fixtures are synthetic.** The MT940 and camt.053 samples in the unit tests use example IBANs
(`CH9300762011623852957`, `CH5604835012345678009`) and round amounts — never paste real statement
lines into tests.

Root element is `message` (attr `minorVersion`) with `header` + `content`; types
come from the `-f` framework standards (`eCH-0044-f`, `eCH-0046-f`, `eCH-0007-f`,
`eCH-0011-f`) plus `eCH-0097`. `schema/test.eCH-0119.v4.0.0.major.xml` is the
canonical minimal example. `src/model.rs` is built to this schema and validates.

## Important constraints

- **Never commit personal/tax data.** `pdf/` (source PDFs) and `data/` (generated XML)
  are git-ignored and contain real personal data. `*.pdf` is ignored globally. Verify
  with `git status` before committing. The `schema/` XSDs are public eCH standards and
  are safe to commit.
- `Cargo.lock` is git-ignored (this is currently a bin-only PoC).
