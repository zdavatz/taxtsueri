//! Reader für **camt.053** (ISO 20022 «Bank-to-Customer Statement», Nachfolger von
//! MT940). Mappt eine camt.053-XML in die bestehende [`crate::mt940::Statement`], damit
//! die gesamte Pipeline (Kategorisierung, Cash-Flow-Rechnung, Konto-Position) unverändert
//! weiterläuft.
//!
//! Vorteil gegenüber MT940: **strukturierte Felder** — Gegenpartei (`RltdPties`),
//! Verwendungszweck (`RmtInf/Ustrd`), Bank-Buchungscode (`BkTxCd`) und die Bank-Narrative
//! (`AddtlNtryInf`) liegen getrennt vor und ergeben eine deutlich bessere Beschreibung
//! für `mt940::category()` als der MT940-`:86:`-Freitext.

use crate::mt940::{Balance, Statement, Transaction};
use serde::Deserialize;

// --- camt.053-Teilbaum (nur die genutzten Elemente; Namespace wird ignoriert) ---

#[derive(Debug, Deserialize)]
pub(crate) struct Document {
    #[serde(rename = "BkToCstmrStmt")]
    pub(crate) msg: BkToCstmrStmt,
}

#[derive(Debug, Deserialize)]
pub(crate) struct BkToCstmrStmt {
    #[serde(rename = "Stmt", default)]
    pub(crate) stmt: Vec<Stmt>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Stmt {
    #[serde(rename = "Acct", default)]
    pub(crate) acct: Option<Acct>,
    #[serde(rename = "Bal", default)]
    pub(crate) bal: Vec<Bal>,
    #[serde(rename = "Ntry", default)]
    pub(crate) ntry: Vec<Ntry>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Acct {
    #[serde(rename = "Id", default)]
    pub(crate) id: Option<AcctId>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct AcctId {
    #[serde(rename = "IBAN", default)]
    pub(crate) iban: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Amt {
    #[serde(rename = "@Ccy", default)]
    pub(crate) ccy: String,
    #[serde(rename = "$text", default)]
    pub(crate) val: String,
}

/// `<Dt><Dt>2026-06-01</Dt></Dt>` (Datum kann auch `DtTm` sein — hier genügt `Dt`).
#[derive(Debug, Deserialize)]
pub(crate) struct DtWrap {
    #[serde(rename = "Dt", default)]
    pub(crate) dt: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Bal {
    #[serde(rename = "Tp")]
    pub(crate) tp: BalTp,
    #[serde(rename = "Amt")]
    pub(crate) amt: Amt,
    #[serde(rename = "CdtDbtInd")]
    pub(crate) cdt_dbt: String,
    #[serde(rename = "Dt", default)]
    pub(crate) dt: Option<DtWrap>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct BalTp {
    #[serde(rename = "CdOrPrtry")]
    pub(crate) code: CdOrPrtry,
}

#[derive(Debug, Deserialize)]
pub(crate) struct CdOrPrtry {
    #[serde(rename = "Cd", default)]
    pub(crate) cd: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Ntry {
    #[serde(rename = "Amt")]
    pub(crate) amt: Amt,
    #[serde(rename = "CdtDbtInd")]
    pub(crate) cdt_dbt: String,
    #[serde(rename = "BookgDt", default)]
    pub(crate) bookg_dt: Option<DtWrap>,
    #[serde(rename = "ValDt", default)]
    pub(crate) val_dt: Option<DtWrap>,
    #[serde(rename = "AddtlNtryInf", default)]
    pub(crate) addtl_inf: Option<String>,
    #[serde(rename = "BkTxCd", default)]
    pub(crate) bk_tx_cd: Option<BkTxCd>,
    #[serde(rename = "NtryDtls", default)]
    pub(crate) dtls: Vec<NtryDtls>,
    #[serde(rename = "AcctSvcrRef", default)]
    pub(crate) acct_svcr_ref: Option<String>,
    /// Verweis auf die camt.054 mit den Einzelheiten einer Sammelbuchung.
    #[serde(rename = "AddtlInfInd", default)]
    pub(crate) addtl_inf_ind: Option<AddtlInfInd>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct AddtlInfInd {
    #[serde(rename = "MsgId", default)]
    pub(crate) msg_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct BkTxCd {
    #[serde(rename = "Prtry", default)]
    pub(crate) prtry: Option<Prtry>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Prtry {
    #[serde(rename = "Cd", default)]
    pub(crate) cd: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct NtryDtls {
    #[serde(rename = "Btch", default)]
    pub(crate) btch: Option<Btch>,
    #[serde(rename = "TxDtls", default)]
    pub(crate) tx: Vec<TxDtls>,
}

/// Sammelbuchung: die Einzelzahlungen stehen nur in der camt.054.
#[derive(Debug, Deserialize)]
pub(crate) struct Btch {}

#[derive(Debug, Deserialize)]
pub(crate) struct TxDtls {
    #[serde(rename = "Amt", default)]
    pub(crate) amt: Option<Amt>,
    #[serde(rename = "AmtDtls", default)]
    pub(crate) amt_dtls: Option<AmtDtls>,
    #[serde(rename = "CdtDbtInd", default)]
    pub(crate) cdt_dbt: Option<String>,
    #[serde(rename = "RltdPties", default)]
    pub(crate) pties: Option<RltdPties>,
    #[serde(rename = "RmtInf", default)]
    pub(crate) rmt: Option<RmtInf>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct AmtDtls {
    #[serde(rename = "TxAmt", default)]
    pub(crate) tx_amt: Option<TxAmt>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct TxAmt {
    #[serde(rename = "Amt")]
    pub(crate) amt: Amt,
}

#[derive(Debug, Deserialize)]
pub(crate) struct RltdPties {
    #[serde(rename = "Dbtr", default)]
    pub(crate) dbtr: Option<Party>,
    #[serde(rename = "Cdtr", default)]
    pub(crate) cdtr: Option<Party>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Party {
    /// camt.053.001.08: `Dbtr/Pty/Nm`.
    #[serde(rename = "Pty", default)]
    pub(crate) pty: Option<PartyDetail>,
    /// camt.053/054.001.04: `Dbtr/Nm` direkt.
    #[serde(rename = "Nm", default)]
    pub(crate) nm: Option<String>,
    #[serde(rename = "PstlAdr", default)]
    pub(crate) adr: Option<PstlAdr>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct PartyDetail {
    #[serde(rename = "Nm", default)]
    pub(crate) nm: Option<String>,
    #[serde(rename = "PstlAdr", default)]
    pub(crate) adr: Option<PstlAdr>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct PstlAdr {
    #[serde(rename = "AdrLine", default)]
    pub(crate) adr_line: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct RmtInf {
    #[serde(rename = "Ustrd", default)]
    pub(crate) ustrd: Vec<String>,
    #[serde(rename = "Strd", default)]
    pub(crate) strd: Vec<Strd>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Strd {
    #[serde(rename = "CdtrRefInf", default)]
    pub(crate) cdtr_ref: Option<CdtrRefInf>,
}

/// Strukturierte Referenz, z. B. die QR-Referenz einer QR-Rechnung.
#[derive(Debug, Deserialize)]
pub(crate) struct CdtrRefInf {
    #[serde(rename = "Ref", default)]
    pub(crate) reference: Option<String>,
}

// --- Mapping camt.053 → mt940::Statement ---

/// Dezimaler CHF-Betrag ("150", "73.47", "1200.5") → Rappen.
pub(crate) fn amount_to_cents(s: &str) -> i64 {
    let s = s.trim();
    let neg = s.starts_with('-');
    let s = s.trim_start_matches('-');
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    let int: i64 = int.parse().unwrap_or(0);
    let mut frac: String = frac.chars().take(2).collect();
    while frac.len() < 2 {
        frac.push('0');
    }
    let frac: i64 = frac.parse().unwrap_or(0);
    let cents = int * 100 + frac;
    if neg {
        -cents
    } else {
        cents
    }
}

impl Party {
    /// Name der Partei — `Nm`, sonst die erste `AdrLine` (so liefert die UBS bei
    /// E-Banking-Zahlungen den Zahler). Beide Formen: mit und ohne `Pty`.
    pub(crate) fn name(&self) -> Option<String> {
        let (nm, adr) = match &self.pty {
            Some(d) => (&d.nm, &d.adr),
            None => (&self.nm, &self.adr),
        };
        nm.clone().or_else(|| adr.as_ref().and_then(|a| a.adr_line.first().cloned()))
    }
}

impl TxDtls {
    /// Betrag der Einzeltransaktion (`Amt`, sonst `AmtDtls/TxAmt/Amt`), in Rappen.
    pub(crate) fn amount_cents(&self) -> Option<i64> {
        self.amt
            .as_ref()
            .or(self.amt_dtls.as_ref().and_then(|d| d.tx_amt.as_ref()).map(|t| &t.amt))
            .map(|a| amount_to_cents(&a.val))
    }

    /// Strukturierte Referenz (QR-/Creditor-Referenz), falls vorhanden.
    pub(crate) fn reference(&self) -> Option<String> {
        self.rmt.as_ref()?.strd.iter().find_map(|s| s.cdtr_ref.as_ref()?.reference.clone())
    }
}

/// Parst **eine** camt.053-XML in eine [`Statement`]. Sammelbuchungen bleiben eine
/// Zeile — mit [`parse_with`] werden sie aus camt.054 in Einzelzahlungen aufgelöst.
pub fn parse(xml: &str) -> Result<Statement, String> {
    parse_with(xml, &BatchDetails::default())
}

/// Wie [`parse`], ersetzt aber jede Sammelbuchung, zu der `details` die Einzelzahlungen
/// kennt (camt.054, gleicher Betrag), durch diese Einzelzahlungen.
pub fn parse_with(xml: &str, details: &BatchDetails) -> Result<Statement, String> {
    let doc: Document = quick_xml::de::from_str(xml).map_err(|e| format!("camt.053: {e}"))?;
    let stmt = doc
        .msg
        .stmt
        .into_iter()
        .next()
        .ok_or("camt.053: kein <Stmt>")?;

    let account = stmt
        .acct
        .and_then(|a| a.id)
        .and_then(|i| i.iban)
        .unwrap_or_default();

    let balance = |codes: &[&str]| -> Option<Balance> {
        stmt.bal.iter().find_map(|b| {
            let cd = b.tp.code.cd.as_deref()?;
            if !codes.contains(&cd) {
                return None;
            }
            Some(Balance {
                credit: b.cdt_dbt == "CRDT",
                date: b.dt.as_ref().and_then(|d| d.dt.clone()).unwrap_or_default(),
                currency: b.amt.ccy.clone(),
                amount_cents: amount_to_cents(&b.amt.val),
            })
        })
    };
    // OPBD = Eröffnungssaldo (PRCD = vorheriger Schlusssaldo als Fallback),
    // CLBD = Schlusssaldo.
    let opening = balance(&["OPBD", "PRCD"]);
    let closing = balance(&["CLBD"]);

    let mut transactions = Vec::new();
    for n in stmt.ntry {
        match details.resolve(&account, &n) {
            Some(single) => transactions.extend(single.iter().cloned()),
            None => transactions.push(ntry_to_tx(n)),
        }
    }

    Ok(Statement {
        account,
        opening,
        closing,
        transactions,
    })
}

impl Ntry {
    pub(crate) fn credit(&self) -> bool {
        self.cdt_dbt == "CRDT"
    }

    pub(crate) fn amount_cents(&self) -> i64 {
        amount_to_cents(&self.amt.val)
    }

    pub(crate) fn date(&self) -> String {
        self.val_dt
            .as_ref()
            .and_then(|d| d.dt.clone())
            .or_else(|| self.bookg_dt.as_ref().and_then(|d| d.dt.clone()))
            .unwrap_or_default()
    }

    pub(crate) fn kind(&self) -> String {
        self.bk_tx_cd.as_ref().and_then(|b| b.prtry.as_ref()).and_then(|p| p.cd.clone()).unwrap_or_default()
    }

    /// Ist das eine Sammelbuchung (`NtryDtls/Btch`)?
    pub(crate) fn is_batch(&self) -> bool {
        self.dtls.iter().any(|d| d.btch.is_some())
    }
}

/// Eine Buchung aus Kopf (`Ntry`) und — falls vorhanden — den Einzelheiten einer
/// Transaktion (`TxDtls`). `amount_cents`/`credit` übersteuern den Kopf, wenn die
/// Einzeltransaktion eigene Werte trägt (Einzelzahlung einer Sammelbuchung).
pub(crate) fn tx_from(n: &Ntry, tx: Option<&TxDtls>) -> Transaction {
    let credit = tx.and_then(|t| t.cdt_dbt.as_deref()).map(|c| c == "CRDT").unwrap_or_else(|| n.credit());
    // Gegenpartei: bei Gutschrift der Zahler (Dbtr), bei Belastung der Empfänger (Cdtr).
    let counterparty = tx.and_then(|t| t.pties.as_ref()).and_then(|p| {
        if credit {
            p.dbtr.as_ref().and_then(|d| d.name())
        } else {
            p.cdtr.as_ref().and_then(|c| c.name())
        }
    });
    let remittance: Vec<String> = tx.and_then(|t| t.rmt.as_ref()).map(|r| r.ustrd.clone()).unwrap_or_default();
    let reference = tx.and_then(|t| t.reference());
    // Beschreibung aus strukturierten Feldern zusammensetzen — Futter für category().
    let mut parts: Vec<String> = Vec::new();
    if let Some(c) = &counterparty {
        parts.push(c.clone());
    }
    if let Some(a) = &n.addtl_inf {
        parts.push(a.clone());
    }
    parts.extend(remittance);
    if let Some(r) = reference {
        parts.push(format!("Ref {r}"));
    }
    let description = parts.join(" ");

    Transaction {
        value_date: n.date(),
        credit,
        amount_cents: tx.and_then(|t| t.amount_cents()).unwrap_or_else(|| n.amount_cents()),
        kind: n.kind(),
        booking_type: counterparty.unwrap_or_else(|| n.addtl_inf.clone().unwrap_or_default()),
        description,
    }
}

fn ntry_to_tx(n: Ntry) -> Transaction {
    let first = n.dtls.first().and_then(|d| d.tx.first());
    let mut t = tx_from(&n, first);
    // Der Kopf gilt: eine einzelne TxDtls darf Betrag/Richtung der Buchung nicht ändern.
    t.credit = n.credit();
    t.amount_cents = n.amount_cents();
    t
}

pub use crate::camt054::BatchDetails;

/// Fasst die Tagesauszüge **eines** Kontos zusammen: Buchungen chronologisch
/// zusammengefügt, Eröffnungssaldo vom frühesten Tag, Schlusssaldo vom spätesten.
fn aggregate(mut stmts: Vec<Statement>) -> Statement {
    // Nach Schlusssaldo-Datum (bzw. erster Buchung) sortieren.
    stmts.sort_by(|a, b| {
        let ka = a.closing.as_ref().map(|x| x.date.clone()).unwrap_or_default();
        let kb = b.closing.as_ref().map(|x| x.date.clone()).unwrap_or_default();
        ka.cmp(&kb)
    });
    let account = stmts.iter().find(|s| !s.account.is_empty()).map(|s| s.account.clone()).unwrap_or_default();
    let opening = stmts.first().and_then(|s| s.opening.clone());
    let closing = stmts.last().and_then(|s| s.closing.clone());
    let transactions = stmts.into_iter().flat_map(|s| s.transactions).collect();
    Statement {
        account,
        opening,
        closing,
        transactions,
    }
}

/// Liest mehrere camt.053-Tagesdateien (XML-Strings, in beliebiger Reihenfolge) und
/// liefert **je Konto** eine aggregierte [`Statement`], nach IBAN sortiert. Auszüge
/// verschiedener Konten werden nie vermischt — ihre Salden hätten nichts miteinander zu tun.
pub fn parse_by_account(xmls: &[String]) -> Result<Vec<Statement>, String> {
    parse_by_account_with(xmls, &BatchDetails::default())
}

/// Wie [`parse_by_account`], mit Auflösung der Sammelbuchungen aus camt.054.
pub fn parse_by_account_with(xmls: &[String], details: &BatchDetails) -> Result<Vec<Statement>, String> {
    if xmls.is_empty() {
        return Err("keine camt.053-Dateien".into());
    }
    let mut by_account: std::collections::BTreeMap<String, Vec<Statement>> = std::collections::BTreeMap::new();
    for xml in xmls {
        let stmt = parse_with(xml, details)?;
        by_account.entry(stmt.account.clone()).or_default().push(stmt);
    }
    Ok(by_account.into_values().map(aggregate).collect())
}

/// Aggregiert die camt.053-Tagesdateien **eines** Kontos zu einer [`Statement`].
/// Enthalten die Dateien mehrere Konten, ist das ein Fehler — dafür gibt es
/// [`parse_by_account`].
pub fn parse_many(xmls: &[String]) -> Result<Statement, String> {
    let mut accounts = parse_by_account(xmls)?;
    if accounts.len() > 1 {
        let ibans: Vec<&str> = accounts.iter().map(|s| s.account.as_str()).collect();
        return Err(format!(
            "die Dateien gehören zu {} verschiedenen Konten ({}) — bitte nach Konto getrennt auswerten",
            accounts.len(),
            ibans.join(", ")
        ));
    }
    Ok(accounts.remove(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.08">
  <BkToCstmrStmt>
    <Stmt>
      <Acct><Id><IBAN>CH9300762011623852957</IBAN></Id></Acct>
      <Bal><Tp><CdOrPrtry><Cd>OPBD</Cd></CdOrPrtry></Tp><Amt Ccy="CHF">50000.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>2026-06-01</Dt></Dt></Bal>
      <Bal><Tp><CdOrPrtry><Cd>CLBD</Cd></CdOrPrtry></Tp><Amt Ccy="CHF">48873.47</Amt><CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>2026-06-01</Dt></Dt></Bal>
      <Ntry>
        <Amt Ccy="CHF">73.47</Amt><CdtDbtInd>CRDT</CdtDbtInd>
        <ValDt><Dt>2026-05-31</Dt></ValDt>
        <AddtlNtryInf>Dividend // VN 966021 // WELLS FARGO RG</AddtlNtryInf>
        <NtryDtls><TxDtls><RltdPties><Dbtr><Pty><Nm>WELLS FARGO</Nm></Pty></Dbtr></RltdPties></TxDtls></NtryDtls>
      </Ntry>
      <Ntry>
        <Amt Ccy="CHF">1200.00</Amt><CdtDbtInd>DBIT</CdtDbtInd>
        <ValDt><Dt>2026-06-01</Dt></ValDt>
        <AddtlNtryInf>MIETE BEISPIEL</AddtlNtryInf>
        <NtryDtls><TxDtls><RltdPties><Cdtr><Pty><Nm>Immobilien AG</Nm></Pty></Cdtr></RltdPties></TxDtls></NtryDtls>
      </Ntry>
    </Stmt>
  </BkToCstmrStmt>
</Document>"#;

    #[test]
    fn parses_balances_entries_and_parties() {
        let s = parse(SAMPLE).expect("parse");
        assert_eq!(s.account, "CH9300762011623852957");
        assert_eq!(s.opening.as_ref().unwrap().amount_cents, 5_000_000);
        assert_eq!(s.closing.as_ref().unwrap().amount_cents, 4_887_347);
        assert_eq!(s.transactions.len(), 2);
        // Gutschrift: Gegenpartei = Zahler (Dbtr), Dividende erkennbar.
        assert!(s.transactions[0].credit);
        assert_eq!(s.transactions[0].amount_cents, 7_347);
        assert!(s.transactions[0].description.contains("WELLS FARGO"));
        assert!(s.transactions[0].description.to_lowercase().contains("dividend"));
        // Belastung: Gegenpartei = Empfänger (Cdtr).
        assert!(!s.transactions[1].credit);
        assert!(s.transactions[1].description.contains("Immobilien AG"));
        assert!(s.transactions[1].description.contains("MIETE"));
    }

    #[test]
    fn statements_of_different_accounts_are_kept_apart() {
        let other = SAMPLE.replace("CH9300762011623852957", "CH5604835012345678009");
        let next_day = SAMPLE.replace("2026-06-01", "2026-06-02");
        let xmls = [other, SAMPLE.to_string(), next_day];
        let accounts = parse_by_account(&xmls).expect("parse");
        assert_eq!(accounts.len(), 2);
        assert_eq!(accounts[0].account, "CH5604835012345678009");
        assert_eq!(accounts[0].transactions.len(), 2);
        // Zwei Tage desselben Kontos werden zusammengefasst.
        assert_eq!(accounts[1].account, "CH9300762011623852957");
        assert_eq!(accounts[1].transactions.len(), 4);
        assert_eq!(accounts[1].closing.as_ref().unwrap().date, "2026-06-02");
        // parse_many vermischt nichts, sondern lehnt gemischte Dateien ab.
        assert!(parse_many(&xmls).unwrap_err().contains("2 verschiedenen Konten"));
        assert_eq!(parse_many(&xmls[1..]).unwrap().transactions.len(), 4);
    }

    #[test]
    fn category_uses_structured_fields() {
        let s = parse(SAMPLE).expect("parse");
        // Dividende → Finanzertrag; Miete → Raumaufwand (dank strukturiertem Text).
        assert_eq!(crate::mt940::category(&s.transactions[0]), "Finanzertrag (Dividenden/Zinsen)");
        assert_eq!(crate::mt940::category(&s.transactions[1]), "Raumaufwand");
    }
}
