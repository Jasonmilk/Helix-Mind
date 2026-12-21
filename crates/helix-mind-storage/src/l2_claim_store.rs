//! Durable P3 slice for the ADR-0046 L2 claim ledger.
//!
//! The claim event log is the single persisted truth. `claim_events` stores only
//! append-only JSON events + a SHA-256 previous-hash chain; phase/coverage are
//! never persisted. Loading replays events through `ClaimLedger::replay`, which
//! re-validates every signed claim against the supplied SignerDirectory.

use helix_mind_core::l2_claim::{ClaimEvent, ClaimLedger, ObservationProposal, SignerDirectory};
use helix_mind_core::sha256_digest;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;

pub const CLAIM_CHAIN_GENESIS: &str = "CLAIM_CHAIN_GENESIS";

fn chain_hash(prev: &str, event_json: &str) -> String {
    format!("sha256:{}", sha256_digest(format!("{prev}\n{event_json}").as_bytes()))
}

pub struct ClaimEventStore { conn: Connection }

impl ClaimEventStore {
    pub fn open(path: &Path) -> Result<Self, String> {
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        let s = Self { conn };
        s.ensure_schema()?;
        Ok(s)
    }
    pub fn open_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
        let s = Self { conn };
        s.ensure_schema()?;
        Ok(s)
    }
    fn ensure_schema(&self) -> Result<(), String> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS claim_events (\n\
               seq INTEGER PRIMARY KEY AUTOINCREMENT,\n\
               prev_hash TEXT NOT NULL,\n\
               event_hash TEXT NOT NULL UNIQUE,\n\
               event_json TEXT NOT NULL\n\
             );\n\
             CREATE TABLE IF NOT EXISTS claim_proposals (\n\
               proposal_id TEXT PRIMARY KEY,\n\
               status TEXT NOT NULL,\n\
               created_at TEXT NOT NULL,\n\
               proposal_json TEXT NOT NULL\n\
             );"
        ).map_err(|e| e.to_string())
    }

    /// Insert a pending memory-derived observation proposal. Proposals are not
    /// claim events and never enter the hash-chained claim ledger.
    pub fn insert_proposal(&self, p: &ObservationProposal) -> Result<bool, String> {
        let json = serde_json::to_string(p).map_err(|e| e.to_string())?;
        let n = self.conn.execute(
            "INSERT OR IGNORE INTO claim_proposals(proposal_id,status,created_at,proposal_json) VALUES (?1,?2,?3,?4)",
            params![p.proposal_id, p.status, p.created_at, json],
        ).map_err(|e| e.to_string())?;
        Ok(n > 0)
    }

    pub fn list_proposals(&self, status: Option<&str>, limit: usize) -> Result<Vec<ObservationProposal>, String> {
        let mut stmt = self.conn.prepare(
            "SELECT proposal_json FROM claim_proposals WHERE (?1 IS NULL OR status = ?1) ORDER BY created_at DESC LIMIT ?2"
        ).map_err(|e| e.to_string())?;
        let rows = stmt.query_map(params![status, limit as i64], |row| row.get::<_, String>(0)).map_err(|e| e.to_string())?;
        rows.map(|r| r.map_err(|e| e.to_string()).and_then(|j| serde_json::from_str(&j).map_err(|e| e.to_string()))).collect()
    }

    /// Append one event and commit. This is the only write operation exposed.
    pub fn append(&mut self, event: &ClaimEvent) -> Result<(), String> {
        let json = serde_json::to_string(event).map_err(|e| e.to_string())?;
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        let prev: Option<String> = tx.query_row(
            "SELECT event_hash FROM claim_events ORDER BY seq DESC LIMIT 1",
            [], |row| row.get(0)
        ).optional().map_err(|e| e.to_string())?;
        let prev = prev.unwrap_or_else(|| CLAIM_CHAIN_GENESIS.to_string());
        let hash = chain_hash(&prev, &json);
        tx.execute(
            "INSERT INTO claim_events(prev_hash,event_hash,event_json) VALUES (?1,?2,?3)",
            params![prev, hash, json]
        ).map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Read all rows in sequence order and verify the previous-hash chain before
    /// returning events. Any silent edit to old event_json breaks this check.
    pub fn load_events(&self) -> Result<Vec<ClaimEvent>, String> {
        let mut stmt = self.conn.prepare(
            "SELECT seq, prev_hash, event_hash, event_json FROM claim_events ORDER BY seq ASC"
        ).map_err(|e| e.to_string())?;
        let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        let mut expected_prev = CLAIM_CHAIN_GENESIS.to_string();
        while let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let seq: i64 = row.get(0).map_err(|e| e.to_string())?;
            let prev: String = row.get(1).map_err(|e| e.to_string())?;
            let hash: String = row.get(2).map_err(|e| e.to_string())?;
            let json: String = row.get(3).map_err(|e| e.to_string())?;
            if prev != expected_prev { return Err(format!("CLAIM_EVENT_CHAIN_BROKEN: seq {seq} prev_hash")); }
            if hash != chain_hash(&prev, &json) { return Err(format!("CLAIM_EVENT_CHAIN_BROKEN: seq {seq} event_hash")); }
            let event: ClaimEvent = serde_json::from_str(&json).map_err(|e| format!("CLAIM_EVENT_BAD_JSON: seq {seq}: {e}"))?;
            out.push(event);
            expected_prev = hash;
        }
        Ok(out)
    }

    /// Rebuild the in-memory ledger from the persisted event log and revalidate
    /// claim signatures/roles against the caller-supplied trust directory.
    pub fn load_ledger(&self, directory: SignerDirectory) -> Result<ClaimLedger, String> {
        let events = self.load_events()?;
        ClaimLedger::replay(&events, directory)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{DateTime, Utc};
    use ed25519_dalek::{Signer, SigningKey};
    use helix_mind_core::graph::{ContributorRole, ContributorType, EvidenceType, HonorStamp};
    use helix_mind_core::l2_claim::{
        ClaimKind, ClaimPhase, ClaimVersion, EdgeCandidate, EvidenceKind, Expr, FormalStatement, SlotDef,
        SourceRecord, Statement,
    };
    use std::path::PathBuf;

    fn hk() -> SigningKey { SigningKey::from_bytes(&[33u8; 32]) }
    fn xk() -> SigningKey { SigningKey::from_bytes(&[44u8; 32]) }
    fn when() -> DateTime<Utc> { DateTime::parse_from_rfc3339("2026-12-21T00:00:00Z").unwrap().with_timezone(&Utc) }
    fn stamp(name: &str, kind: ContributorType, role: ContributorRole, l0: Option<&str>, key: &SigningKey) -> HonorStamp {
        HonorStamp { contributor_name: name.into(), contributor_type: kind, l0_hash: l0.map(str::to_string),
            contributor_role: Some(role), public_key: Some(hex::encode(key.verifying_key().to_bytes())),
            evidence_type: EvidenceType::HumanCitation, citation: None, timestamp: when(),
            original_cid: String::new(), signature: String::new() }
    }
    fn directory() -> SignerDirectory {
        let mut d = SignerDirectory::default();
        d.register_human("Jason", hk().verifying_key()).unwrap();
        d.register_helix("l0:test-dash", xk().verifying_key()).unwrap();
        d
    }
    fn signed_claim(id: &str) -> ClaimVersion {
        let mut c = ClaimVersion { claim_id: id.into(), version: 1, name: "test claim".into(), aliases: vec![], language: "en".into(), claim_kind: ClaimKind::Law,
            gloss: "test".into(), formal: Some(FormalStatement { grammar_id: "algebra-v0".into(),
                expression: Statement::Eq { lhs: Expr::var("Q"), rhs: Expr::var("Q") } }),
            scope: vec!["test".into()], assumptions: vec![], sources: vec![],
            authors: vec![
                stamp("Jason", ContributorType::Human, ContributorRole::Originator, None, &hk()),
                stamp("Helix 7th Dash", ContributorType::Helix, ContributorRole::Registrar, Some("l0:test-dash"), &xk()),
            ],
            slots: vec![SlotDef { slot_id: "s1".into(), requirement: "source".into() }],
            retraction_condition: Some("when contradicted".into()), supersedes: None };
        let msg = c.signing_message().unwrap();
        let cid = c.content_cid().unwrap();
        for (a, k) in c.authors.iter_mut().zip([hk(), xk()]) {
            a.original_cid = cid.clone();
            a.signature = hex::encode(k.sign(&msg).to_bytes());
        }
        c
    }
    fn seed_ledger() -> ClaimLedger {
        let mut l = ClaimLedger::with_directory(directory());
        let c = signed_claim("persisted");
        l.add_claim(c.clone()).unwrap();
        l.add_source(SourceRecord { source_id: "src".into(), url: "https://example.invalid/s".into(),
            permanent_ref: Some("oldid:1".into()), fetched_at: "2026-12-21T00:00:00Z".into(),
            content_hash: "sha256:test".into(), excerpt: "x".into(), source_class: "primary".into(), license: None }).unwrap();
        l.add_edge(EdgeCandidate { edge_id: "edge".into(), target_claim_id: "persisted".into(), target_version: 1,
            target_slot_id: "s1".into(), kind: EvidenceKind::Source, source_ref: "src".into(), premises: vec![] });
        l.admit("edge", "verifier");
        l
    }
    fn temp_path(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("helix_l2_claim_{}_{}.sqlite", tag, uuid::Uuid::new_v4()));
        p
    }
    fn cleanup(p: &Path) { let _ = std::fs::remove_file(p); }

    #[test]
    fn append_reopen_load_ledger_same_phase_and_hash() {
        let path = temp_path("reopen");
        let ledger = seed_ledger();
        {
            let mut store = ClaimEventStore::open(&path).unwrap();
            for e in ledger.events() { store.append(e).unwrap(); }
        }
        let store = ClaimEventStore::open(&path).unwrap();
        assert_eq!(store.load_events().unwrap(), ledger.events());
        let loaded = store.load_ledger(directory()).unwrap();
        assert_eq!(loaded.phase("persisted").unwrap(), ledger.phase("persisted").unwrap());
        assert_eq!(loaded.phase("persisted").unwrap().phase, ClaimPhase::Crystal);
        assert_eq!(loaded.events().len(), ledger.events().len());
        cleanup(&path);
    }

    #[test]
    fn tampered_event_json_breaks_chain_and_duplicate_admit_is_idempotent_for_phase() {
        let path = temp_path("tamper");
        let ledger = seed_ledger();
        let mut store = ClaimEventStore::open(&path).unwrap();
        for e in ledger.events() { store.append(e).unwrap(); }
        let before = store.load_ledger(directory()).unwrap().phase("persisted").unwrap();
        store.append(&ClaimEvent::Admit { edge_id: "edge".into(), actor: "verifier".into() }).unwrap();
        let after = store.load_ledger(directory()).unwrap().phase("persisted").unwrap();
        assert_eq!(before, after);
        drop(store);
        let conn = Connection::open(&path).unwrap();
        conn.execute("UPDATE claim_events SET event_json='{}' WHERE seq=1", []).unwrap();
        drop(conn);
        let store = ClaimEventStore::open(&path).unwrap();
        assert!(store.load_events().unwrap_err().contains("CLAIM_EVENT_CHAIN_BROKEN"));
        cleanup(&path);
    }
}
