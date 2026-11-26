//! Reader für **camt.054** (ISO 20022 «Bank-to-Customer Debit/Credit Notification»),
//! per EBICS als Auftragsart `Z54` abgeholt.
//!
//! Wozu: Im camt.053-Kontoauszug ist eine **Sammelbuchung** (`NtryDtls/Btch`, z. B.
//! gesammelte QR-Rechnungs-Zahlungen) nur eine Zeile mit dem Total — ohne Zahler, ohne
//! Referenz. Die camt.053-Buchung verweist mit `AddtlInfInd/MsgId` auf die camt.054
//! (`GrpHdr/MsgId`), deren `TxDtls` jede Einzelzahlung mit Zahler, QR-Referenz und
//! Betrag tragen. [`BatchDetails`] sammelt diese Einzelzahlungen, und
//! [`crate::camt053::parse_with`] setzt sie anstelle der Sammelbuchung ein.
//!
//! Die camt.054 hat dieselben `Ntry`/`TxDtls`-Elemente wie die camt.053; die Strukturen
//! aus [`crate::camt053`] werden wiederverwendet. Der Namespace (`.001.04`/`.001.08`)
//! wird nicht geprüft.

use crate::camt053::{tx_from, Acct, Ntry};
use crate::mt940::Transaction;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
struct Document {
    #[serde(rename = "BkToCstmrDbtCdtNtfctn")]
    msg: Msg,
}

#[derive(Debug, Deserialize)]
struct Msg {
    #[serde(rename = "GrpHdr")]
    grp_hdr: GrpHdr,
    #[serde(rename = "Ntfctn", default)]
    ntfctn: Vec<Ntfctn>,
}

#[derive(Debug, Deserialize)]
struct GrpHdr {
    #[serde(rename = "MsgId", default)]
    msg_id: String,
}

#[derive(Debug, Deserialize)]
struct Ntfctn {
    #[serde(rename = "Acct", default)]
    acct: Option<Acct>,
    #[serde(rename = "Ntry", default)]
    ntry: Vec<Ntry>,
}

/// Eine avisierte Buchung mit ihren Einzeltransaktionen.
#[derive(Debug, Clone, PartialEq)]
pub struct NotifiedEntry {
    pub credit: bool,
    pub total_cents: i64,
    pub acct_svcr_ref: Option<String>,
    /// Einzelzahlungen (je `TxDtls` eine), Datum und Buchungscode vom Kopf.
    pub transactions: Vec<Transaction>,
}

/// Eine Benachrichtigung für **ein** Konto.
#[derive(Debug, Clone, PartialEq)]
pub struct Notification {
    pub account: String,
    pub msg_id: String,
    pub entries: Vec<NotifiedEntry>,
}

/// Ist der Text eine camt.054 (und keine camt.053)?
pub fn is_notification(xml: &str) -> bool {
    xml.contains("BkToCstmrDbtCdtNtfctn")
}

/// Parst eine camt.054-XML: je `Ntfctn` (Konto) eine [`Notification`].
pub fn parse(xml: &str) -> Result<Vec<Notification>, String> {
    let doc: Document = quick_xml::de::from_str(xml).map_err(|e| format!("camt.054: {e}"))?;
    let msg_id = doc.msg.grp_hdr.msg_id.trim().to_string();
    if doc.msg.ntfctn.is_empty() {
        return Err("camt.054: kein <Ntfctn>".into());
    }
    Ok(doc
        .msg
        .ntfctn
        .into_iter()
        .map(|n| Notification {
            account: n.acct.and_then(|a| a.id).and_then(|i| i.iban).unwrap_or_default(),
            msg_id: msg_id.clone(),
            entries: n
                .ntry
                .iter()
                .map(|e| NotifiedEntry {
                    credit: e.credit(),
                    total_cents: e.amount_cents(),
                    acct_svcr_ref: e.acct_svcr_ref.clone(),
                    transactions: e.dtls.iter().flat_map(|d| d.tx.iter()).map(|t| tx_from(e, Some(t))).collect(),
                })
                .collect(),
        })
        .collect())
}

/// Einzelzahlungen zu Sammelbuchungen, aus beliebig vielen camt.054 gesammelt.
///
/// Zugeordnet wird je Konto über die Nachrichten-ID (camt.053 `AddtlInfInd/MsgId` =
/// camt.054 `GrpHdr/MsgId`) plus Betrag und Richtung, ersatzweise über die
/// `AcctSvcrRef` der Buchung. Eingesetzt wird nur, wenn die Einzelbeträge genau das
/// Total der Sammelbuchung ergeben — sonst bleibt die Sammelzeile stehen.
#[derive(Debug, Default)]
pub struct BatchDetails {
    by_key: HashMap<String, Vec<Transaction>>,
}

fn msg_key(account: &str, msg_id: &str, credit: bool, cents: i64) -> String {
    format!("{account}|msg|{}|{}|{cents}", msg_id.trim(), if credit { "C" } else { "D" })
}

fn ref_key(account: &str, reference: &str) -> String {
    format!("{account}|ref|{}", reference.trim())
}

impl BatchDetails {
    /// Liest camt.054-Texte; andere Dateien (camt.053) werden übergangen.
    pub fn from_xmls(xmls: &[String]) -> Result<Self, String> {
        let mut details = Self::default();
        for xml in xmls.iter().filter(|x| is_notification(x)) {
            details.add(&parse(xml)?);
        }
        Ok(details)
    }

    pub fn add(&mut self, notifications: &[Notification]) {
        for n in notifications {
            for e in n.entries.iter().filter(|e| !e.transactions.is_empty()) {
                self.by_key.insert(msg_key(&n.account, &n.msg_id, e.credit, e.total_cents), e.transactions.clone());
                if let Some(r) = &e.acct_svcr_ref {
                    self.by_key.insert(ref_key(&n.account, r), e.transactions.clone());
                }
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.by_key.is_empty()
    }

    /// Einzelzahlungen für eine camt.053-Sammelbuchung, falls bekannt und stimmig.
    pub(crate) fn resolve(&self, account: &str, n: &Ntry) -> Option<&[Transaction]> {
        if !n.is_batch() || self.by_key.is_empty() {
            return None;
        }
        let total = n.amount_cents();
        let by_msg = n
            .addtl_inf_ind
            .as_ref()
            .and_then(|i| i.msg_id.as_deref())
            .and_then(|m| self.by_key.get(&msg_key(account, m, n.credit(), total)));
        let by_ref = || n.acct_svcr_ref.as_deref().and_then(|r| self.by_key.get(&ref_key(account, r)));
        let found = by_msg.or_else(by_ref)?;
        let signed = |t: &Transaction| if t.credit == n.credit() { t.amount_cents } else { -t.amount_cents };
        (found.iter().map(signed).sum::<i64>() == total).then_some(found.as_slice())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Synthetische camt.054 (Beispiel-IBAN, runde Beträge): eine Sammelgutschrift über
    /// CHF 30 aus zwei QR-Zahlungen — eine mit `Dbtr/Pty`, eine mit `Dbtr/Nm` direkt.
    pub(crate) const NOTIFICATION: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.054.001.04">
  <BkToCstmrDbtCdtNtfctn>
    <GrpHdr><MsgId>MSG-054-1</MsgId><CreDtTm>2026-06-02T06:00:00</CreDtTm></GrpHdr>
    <Ntfctn>
      <Id>N1</Id>
      <Acct><Id><IBAN>CH9300762011623852957</IBAN></Id></Acct>
      <Ntry>
        <Amt Ccy="CHF">30.00</Amt><CdtDbtInd>CRDT</CdtDbtInd>
        <BookgDt><Dt>2026-06-01</Dt></BookgDt><ValDt><Dt>2026-06-01</Dt></ValDt>
        <AcctSvcrRef>REF-B1</AcctSvcrRef>
        <BkTxCd><Prtry><Cd>Z12</Cd></Prtry></BkTxCd>
        <NtryDtls>
          <Btch><NbOfTxs>2</NbOfTxs></Btch>
          <TxDtls>
            <Amt Ccy="CHF">10.00</Amt><CdtDbtInd>CRDT</CdtDbtInd>
            <RltdPties><Dbtr><Pty><Nm>Erika Beispiel</Nm></Pty></Dbtr></RltdPties>
            <RmtInf><Strd><CdtrRefInf><Ref>210000000003139471430009017</Ref></CdtrRefInf></Strd></RmtInf>
          </TxDtls>
          <TxDtls>
            <AmtDtls><TxAmt><Amt Ccy="CHF">20.00</Amt></TxAmt></AmtDtls><CdtDbtInd>CRDT</CdtDbtInd>
            <RltdPties><Dbtr><Nm>Muster AG</Nm></Dbtr></RltdPties>
            <RmtInf><Ustrd>Rechnung 42</Ustrd></RmtInf>
          </TxDtls>
        </NtryDtls>
        <AddtlNtryInf>QR-Sammelgutschrift</AddtlNtryInf>
      </Ntry>
    </Ntfctn>
  </BkToCstmrDbtCdtNtfctn>
</Document>"#;

    /// Der zugehörige camt.053-Tagesauszug: die Sammelbuchung als eine Zeile.
    fn statement(msg_id: &str, amount: &str) -> String {
        format!(
            r#"<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.04"><BkToCstmrStmt><Stmt>
<Acct><Id><IBAN>CH9300762011623852957</IBAN></Id></Acct>
<Bal><Tp><CdOrPrtry><Cd>CLBD</Cd></CdOrPrtry></Tp><Amt Ccy="CHF">130.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>2026-06-01</Dt></Dt></Bal>
<Ntry><Amt Ccy="CHF">{amount}</Amt><CdtDbtInd>CRDT</CdtDbtInd><ValDt><Dt>2026-06-01</Dt></ValDt><AcctSvcrRef>OTHER</AcctSvcrRef>
<AddtlInfInd><MsgNmId>camt.054.001.04</MsgNmId><MsgId>{msg_id}</MsgId></AddtlInfInd>
<NtryDtls><Btch><NbOfTxs>2</NbOfTxs></Btch></NtryDtls><AddtlNtryInf>QR-Sammelgutschrift</AddtlNtryInf></Ntry>
<Ntry><Amt Ccy="CHF">5.00</Amt><CdtDbtInd>DBIT</CdtDbtInd><ValDt><Dt>2026-06-01</Dt></ValDt><AddtlNtryInf>Gebuehr</AddtlNtryInf></Ntry>
</Stmt></BkToCstmrStmt></Document>"#
        )
    }

    #[test]
    fn parses_single_transactions_with_payer_and_reference() {
        assert!(is_notification(NOTIFICATION));
        let n = parse(NOTIFICATION).unwrap();
        assert_eq!(n.len(), 1);
        assert_eq!((n[0].account.as_str(), n[0].msg_id.as_str()), ("CH9300762011623852957", "MSG-054-1"));
        let e = &n[0].entries[0];
        assert_eq!(e.total_cents, 3_000);
        assert_eq!(e.transactions.len(), 2);
        assert_eq!(e.transactions[0].amount_cents, 1_000);
        assert_eq!(e.transactions[0].booking_type, "Erika Beispiel");
        assert!(e.transactions[0].description.contains("Ref 210000000003139471430009017"));
        assert_eq!(e.transactions[1].amount_cents, 2_000);
        assert_eq!(e.transactions[1].booking_type, "Muster AG");
        assert!(e.transactions[1].description.contains("Rechnung 42"));
        assert_eq!(e.transactions[1].value_date, "2026-06-01");
    }

    #[test]
    fn batch_in_statement_is_replaced_by_single_payments() {
        let details = BatchDetails::from_xmls(&[NOTIFICATION.to_string(), statement("MSG-054-1", "30.00")]).unwrap();
        let s = crate::camt053::parse_with(&statement("MSG-054-1", "30.00"), &details).unwrap();
        let amounts: Vec<i64> = s.transactions.iter().map(|t| t.amount_cents).collect();
        assert_eq!(amounts, [1_000, 2_000, 500]);
        assert_eq!(s.total_credit_cents(), 3_000);

        // Ohne camt.054 bleibt die Sammelzeile.
        assert_eq!(crate::camt053::parse(&statement("MSG-054-1", "30.00")).unwrap().transactions.len(), 2);
        // Andere Nachricht oder abweichendes Total: nicht ersetzen.
        assert_eq!(crate::camt053::parse_with(&statement("MSG-OTHER", "30.00"), &details).unwrap().transactions.len(), 2);
        assert_eq!(crate::camt053::parse_with(&statement("MSG-054-1", "31.00"), &details).unwrap().transactions.len(), 2);
    }

    #[test]
    fn other_account_is_not_matched() {
        let details = BatchDetails::from_xmls(&[NOTIFICATION.replace("CH9300762011623852957", "CH5604835012345678009")]).unwrap();
        assert_eq!(crate::camt053::parse_with(&statement("MSG-054-1", "30.00"), &details).unwrap().transactions.len(), 2);
    }
}
