//! Conversation record store (writer A, 2026-12-17).
//!
//! This is the human-facing conversation record. Mind owns the truth; the body
//! (anaphase) only sends the raw entries of a completed turn and carries the
//! resulting tail to the UI. It is NOT the model's context: model context uses
//! the current Lodestone document/state.
//!
//! Shape borrowed from big-company practice: a stable conversation id, an
//! append-only item list with a monotonic seq, an idempotent turn key, and a
//! bounded tail read with a watermark. No timestamps are projected.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug)]
pub enum ConversationError {
    Invalid(String),
    Conflict(String),
    Io(String),
}

impl std::fmt::Display for ConversationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConversationError::Invalid(m) => write!(f, "invalid: {m}"),
            ConversationError::Conflict(m) => write!(f, "conflict: {m}"),
            ConversationError::Io(m) => write!(f, "io: {m}"),
        }
    }
}

impl std::error::Error for ConversationError {}

fn io_err(e: std::io::Error) -> ConversationError {
    ConversationError::Io(e.to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConversationEntry {
    pub seq: u64,
    pub role: String,
    pub text: String,
    /// Idempotency key for the turn that wrote this entry; not part of the
    /// projected ConversationView.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub turn_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversationInput {
    pub role: String,
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConversationAppendOutcome {
    pub as_of_seq: u64,
    pub entries: Vec<ConversationEntry>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConversationTailOutcome {
    pub entries: Vec<ConversationEntry>,
    pub as_of_seq: u64,
    pub has_more: bool,
}

pub struct ConversationStore {
    root: PathBuf,
    lock: Mutex<()>,
}

fn validate_id(id: &str) -> Result<(), ConversationError> {
    if id.is_empty() || id.len() > 128 || id == "." || id == ".." {
        return Err(ConversationError::Invalid("bad conversation_id".into()));
    }
    if !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.') {
        return Err(ConversationError::Invalid("conversation_id has unsafe characters".into()));
    }
    Ok(())
}

fn valid_role(role: &str) -> bool {
    matches!(role, "driver" | "helix" | "system")
}

fn validate_card(card: &str) -> Result<String, ConversationError> {
    let card = card.trim();
    let p = std::path::Path::new(card);
    let comps: Vec<_> = p.components().collect();
    if card.is_empty()
        || p.is_absolute()
        || comps.is_empty()
        || comps.iter().any(|c| !matches!(c, std::path::Component::Normal(_)))
        || p.extension().and_then(|s| s.to_str()) != Some("md")
    {
        return Err(ConversationError::Invalid(format!(
            "card must be a plain relative .md path (no '..'): {card}"
        )));
    }
    Ok(card.to_string())
}

impl ConversationStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into(), lock: Mutex::new(()) }
    }

    fn path(&self, id: &str) -> Result<PathBuf, ConversationError> {
        validate_id(id)?;
        Ok(self.root.join(format!("{id}.jsonl")))
    }

    fn load(&self, id: &str) -> Result<Vec<ConversationEntry>, ConversationError> {
        let path = self.path(id)?;
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path).map_err(io_err)?;
        let mut entries = Vec::new();
        for (line_no, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let e: ConversationEntry = serde_json::from_str(line).map_err(|e| {
                ConversationError::Io(format!("corrupt conversation line {}: {e}", line_no + 1))
            })?;
            entries.push(e);
        }
        Ok(entries)
    }

    fn load_bindings(&self) -> Result<BTreeMap<String, String>, ConversationError> {
        let path = self.root.join("bindings.json");
        if !path.exists() {
            return Ok(BTreeMap::new());
        }
        let text = fs::read_to_string(&path).map_err(io_err)?;
        serde_json::from_str(&text).map_err(|e| ConversationError::Io(format!("corrupt bindings.json: {e}")))
    }

    /// Bind one conversation root to its one experience card. 1:1; a second
    /// different card is a conflict, never a silent overwrite.
    pub fn bind_card(&self, conversation_id: &str, card: &str) -> Result<(), ConversationError> {
        let _g = self.lock.lock().map_err(|_| ConversationError::Io("lock poisoned".into()))?;
        validate_id(conversation_id)?;
        let card = validate_card(card)?;
        let mut bindings = self.load_bindings()?;
        if let Some(existing) = bindings.get(conversation_id) {
            return if existing == &card {
                Ok(())
            } else {
                Err(ConversationError::Conflict(format!(
                    "conversation is already bound to {existing}, not {card}"
                )))
            };
        }
        bindings.insert(conversation_id.to_string(), card);
        fs::create_dir_all(&self.root).map_err(io_err)?;
        fs::write(
            self.root.join("bindings.json"),
            serde_json::to_string_pretty(&bindings).map_err(|e| ConversationError::Io(e.to_string()))?,
        )
        .map_err(io_err)?;
        Ok(())
    }

    /// The minimal resolution: conversation root -> bound card path (or absent).
    pub fn card_for(&self, conversation_id: &str) -> Result<Option<String>, ConversationError> {
        let _g = self.lock.lock().map_err(|_| ConversationError::Io("lock poisoned".into()))?;
        validate_id(conversation_id)?;
        Ok(self.load_bindings()?.get(conversation_id).cloned())
    }

    pub fn append(
        &self,
        conversation_id: &str,
        turn_key: &str,
        inputs: &[ConversationInput],
    ) -> Result<ConversationAppendOutcome, ConversationError> {
        let _g = self.lock.lock().map_err(|_| ConversationError::Io("lock poisoned".into()))?;
        validate_id(conversation_id)?;
        if turn_key.trim().is_empty() {
            return Err(ConversationError::Invalid("turn_key is empty".into()));
        }
        if inputs.is_empty() {
            return Err(ConversationError::Invalid("entries are empty".into()));
        }
        for input in inputs {
            if !valid_role(&input.role) {
                return Err(ConversationError::Invalid(format!("unknown role: {}", input.role)));
            }
        }

        let path = self.path(conversation_id)?;
        let mut entries = self.load(conversation_id)?;

        // A retry of the same turn is a no-op (or, after a partially written
        // turn, completes the remaining entries). Reusing a key for different
        // content is a conflict, never a silent overwrite.
        let existing: Vec<&ConversationEntry> = entries.iter().filter(|e| e.turn_key == turn_key).collect();
        if existing.len() > inputs.len() {
            return Err(ConversationError::Conflict("turn_key has more entries than this turn".into()));
        }
        for (i, e) in existing.iter().enumerate() {
            if e.role != inputs[i].role || e.text != inputs[i].text {
                return Err(ConversationError::Conflict("turn_key reused with different content".into()));
            }
        }
        let start = existing.len();
        let mut next_seq = entries.iter().map(|e| e.seq).max().unwrap_or(0) + 1;
        let mut added = Vec::new();
        for input in &inputs[start..] {
            let e = ConversationEntry {
                seq: next_seq,
                role: input.role.clone(),
                text: input.text.clone(),
                turn_key: turn_key.to_string(),
            };
            next_seq += 1;
            entries.push(e.clone());
            added.push(e);
        }

        if !added.is_empty() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(io_err)?;
            }
            let mut file = OpenOptions::new().create(true).append(true).open(&path).map_err(io_err)?;
            let mut buf = String::new();
            for e in &added {
                buf.push_str(&serde_json::to_string(e).map_err(|e| ConversationError::Io(e.to_string()))?);
                buf.push('\n');
            }
            file.write_all(buf.as_bytes()).map_err(io_err)?;
            let _ = file.sync_data();
        }
        let as_of_seq = entries.iter().map(|e| e.seq).max().unwrap_or(0);
        Ok(ConversationAppendOutcome { as_of_seq, entries: added })
    }

    pub fn tail(
        &self,
        conversation_id: &str,
        limit: u32,
    ) -> Result<ConversationTailOutcome, ConversationError> {
        let _g = self.lock.lock().map_err(|_| ConversationError::Io("lock poisoned".into()))?;
        validate_id(conversation_id)?;
        let entries = self.load(conversation_id)?;
        let as_of_seq = entries.iter().map(|e| e.seq).max().unwrap_or(0);
        let take = if limit == 0 { 50usize } else { limit.min(200) as usize };
        let start = entries.len().saturating_sub(take);
        let window = entries[start..].to_vec();
        let has_more = start > 0;
        Ok(ConversationTailOutcome { entries: window, as_of_seq, has_more })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(role: &str, text: &str) -> ConversationInput {
        ConversationInput { role: role.into(), text: text.into() }
    }

    fn tmp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("hm_conv_{name}_{}", uuid::Uuid::new_v4()))
    }

    #[test]
    fn append_then_tail_is_bounded_and_survives_reopen() {
        let root = tmp("roundtrip");
        let store = ConversationStore::new(&root);
        store
            .append(
                "run-abc-p1",
                "turn-1",
                &[input("driver", "hello"), input("helix", "hi")],
            )
            .unwrap();
        let again = ConversationStore::new(&root);
        let tail = again.tail("run-abc-p1", 1).unwrap();
        assert_eq!(tail.as_of_seq, 2);
        assert_eq!(tail.entries.len(), 1);
        assert_eq!(tail.entries[0].text, "hi");
        assert!(tail.has_more);
        let all = again.tail("run-abc-p1", 10).unwrap();
        assert_eq!(all.entries.iter().map(|e| e.seq).collect::<Vec<_>>(), vec![1, 2]);
        assert!(!all.has_more);
    }

    #[test]
    fn same_turn_key_is_idempotent_and_different_content_conflicts() {
        let store = ConversationStore::new(tmp("idem"));
        let first = store.append("c1", "t1", &[input("driver", "q"), input("helix", "a")]).unwrap();
        let second = store.append("c1", "t1", &[input("driver", "q"), input("helix", "a")]).unwrap();
        assert_eq!(first.as_of_seq, 2);
        assert_eq!(second.as_of_seq, 2);
        assert!(second.entries.is_empty());
        let bad = store.append("c1", "t1", &[input("driver", "other"), input("helix", "a")]);
        assert!(matches!(bad, Err(ConversationError::Conflict(_))));
        assert_eq!(store.tail("c1", 10).unwrap().entries.len(), 2);
    }

    #[test]
    fn rejects_unsafe_ids_and_unknown_roles() {
        let store = ConversationStore::new(tmp("validate"));
        assert!(matches!(store.tail("../x", 10), Err(ConversationError::Invalid(_))));
        assert!(matches!(
            store.append("c1", "t1", &[input("robot", "x")]),
            Err(ConversationError::Invalid(_))
        ));
        assert!(matches!(store.append("c1", "", &[input("driver", "x")]), Err(ConversationError::Invalid(_))));
    }

    #[test]
    fn a_partial_turn_is_completed_by_the_same_key() {
        let store = ConversationStore::new(tmp("partial"));
        store.append("c1", "t1", &[input("driver", "q"), input("helix", "a")]).unwrap();
        // Simulate the first entry of a partially written turn, then retry the full turn.
        let full = store.append("c1", "t2", &[input("driver", "q2"), input("helix", "a2")]).unwrap();
        assert_eq!(full.entries.len(), 2);
        let first_only = store.append("c1", "t3", &[input("driver", "q3")]).unwrap();
        assert_eq!(first_only.as_of_seq, 5);
        let retried = store.append("c1", "t3", &[input("driver", "q3"), input("helix", "a3")]).unwrap();
        assert_eq!(retried.entries.len(), 1);
        assert_eq!(retried.as_of_seq, 6);
    }

    #[test]
    fn conversation_card_binding_is_one_to_one_and_readable() {
        let store = ConversationStore::new(tmp("bind"));
        assert_eq!(store.card_for("c1").unwrap(), None);
        store.bind_card("c1", "sessions/c1.md").unwrap();
        assert_eq!(store.card_for("c1").unwrap().as_deref(), Some("sessions/c1.md"));
        store.bind_card("c1", "sessions/c1.md").unwrap(); // idempotent
        assert!(matches!(
            store.bind_card("c1", "sessions/other.md"),
            Err(ConversationError::Conflict(_))
        ));
        assert_eq!(store.card_for("c1").unwrap().as_deref(), Some("sessions/c1.md"));
        assert!(matches!(store.bind_card("c1", "../x.md"), Err(ConversationError::Invalid(_))));
    }
}
