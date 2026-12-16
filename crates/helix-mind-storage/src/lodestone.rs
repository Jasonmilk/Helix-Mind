//! Lodestone card store (minimal tool contract, 2026-12-17).
//!
//! A card is a Lodestone document (mddag v2.0-draft). Cards are addressed by a
//! stable relative path under `root`; pointers, signatures and operation audits
//! live OUTSIDE the document in a side journal (this is the Mind layer, not the
//! Lodestone protocol). No wall clock is read here: physical time belongs to
//! Anaphase; the caller may attach it at its own audit layer.

use mddag::{ops, project, scan, slug::slugify};
use serde_json::{json, Value};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

#[derive(Debug)]
pub enum LodestoneError {
    Invalid(String),
    NotFound(String),
    Conflict(String),
    Io(String),
}

impl std::fmt::Display for LodestoneError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LodestoneError::Invalid(m) => write!(f, "invalid: {m}"),
            LodestoneError::NotFound(m) => write!(f, "not_found: {m}"),
            LodestoneError::Conflict(m) => write!(f, "conflict: {m}"),
            LodestoneError::Io(m) => write!(f, "io: {m}"),
        }
    }
}

impl std::error::Error for LodestoneError {}

fn io_err(e: std::io::Error) -> LodestoneError {
    LodestoneError::Io(e.to_string())
}

fn diag_strings(doc: &mddag::Doc) -> Vec<String> {
    doc.diagnostics
        .iter()
        .map(|d| format!("{:?} {}:{} {}", d.severity, d.code, d.line, d.message))
        .collect()
}

#[derive(Debug, Clone, Default)]
pub struct LodestoneReadOutcome {
    pub text: String,
    pub diagnostics: Vec<String>,
    /// Same order as the `lodes` text; empty for `lode`/`body` reads.
    pub slugs: Vec<String>,
    /// Short handles (same order as `slugs`): mind-side aliases, not Lodestone protocol.
    pub handles: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct LodestoneApplyOutcome {
    pub text: String,
    pub audit: String,
    pub diagnostics: Vec<String>,
    pub event_seq: u64,
    pub slug: String,
    /// Short handle (e.g. @r3) for the resolved lode.
    pub handle: String,
    /// Accepted `absorb` revisions recorded for this lode (journal-derived cue).
    pub accepted_revisions: u64,
}

/// One apply request. `op` is one of add_lode / absorb / converge / self_sign /
/// compress / move_pointer. `text` is the body for add_lode and absorb, the
/// summary for compress; `topic` is used by move_pointer; `signer`/`reason` by
/// self_sign (empty signer becomes helix).
#[derive(Debug, Clone, Default)]
pub struct LodestoneApplyRequest {
    pub card: String,
    pub op: String,
    pub slug: String,
    pub title: String,
    pub text: String,
    pub topic: String,
    pub signer: String,
    pub reason: String,
}

pub struct LodestoneStore {
    root: PathBuf,
    lock: Mutex<()>,
}

impl LodestoneStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into(), lock: Mutex::new(()) }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, ()> {
        self.lock.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn card_path(&self, card: &str) -> Result<PathBuf, LodestoneError> {
        let card = card.trim();
        if card.is_empty() {
            return Err(LodestoneError::Invalid("card is empty".into()));
        }
        let p = Path::new(card);
        if p.is_absolute() {
            return Err(LodestoneError::Invalid(format!("card must be relative: {card}")));
        }
        let comps: Vec<_> = p.components().collect();
        if comps.is_empty()
            || comps.iter().any(|c| !matches!(c, Component::Normal(_)))
            || p.extension().and_then(|s| s.to_str()) != Some("md")
        {
            return Err(LodestoneError::Invalid(format!(
                "card must be a plain relative .md path (no '..'): {card}"
            )));
        }
        Ok(self.root.join(p))
    }

    fn read_card(&self, card: &str) -> Result<(PathBuf, String), LodestoneError> {
        let path = self.card_path(card)?;
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(LodestoneError::NotFound(format!("card not found: {card}")))
            }
            Err(e) => return Err(io_err(e)),
        };
        Ok((path, text))
    }

    fn write_text(&self, path: &Path, text: &str) -> Result<(), LodestoneError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(io_err)?;
        }
        fs::write(path, text).map_err(io_err)
    }

    fn append_event(&self, event: &Value) -> Result<u64, LodestoneError> {
        use std::io::Write;
        let path = self.root.join("lodestone-events.jsonl");
        let existing = fs::read_to_string(&path).unwrap_or_default();
        let seq = existing.lines().filter(|l| !l.trim().is_empty()).count() as u64 + 1;
        if self.root.exists() {
            fs::create_dir_all(&self.root).map_err(io_err)?;
        }
        let mut f = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(io_err)?;
        let mut line = event.clone();
        line["seq"] = json!(seq);
        writeln!(f, "{}", serde_json::to_string(&line).map_err(|e| io_err(std::io::Error::new(std::io::ErrorKind::Other, e)))?)
            .map_err(io_err)?;
        Ok(seq)
    }

    fn read_pointers(&self) -> Result<Value, LodestoneError> {
        let path = self.root.join("pointers.json");
        match fs::read_to_string(&path) {
            Ok(s) => {
                let v: Value = serde_json::from_str(&s)
                    .map_err(|e| LodestoneError::Io(format!("pointers.json invalid: {e}")))?;
                if v.is_object() { Ok(v) } else { Err(LodestoneError::Io("pointers.json is not an object".into())) }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
            Err(e) => Err(io_err(e)),
        }
    }

    fn read_handles(&self) -> Result<Value, LodestoneError> {
        let path = self.root.join("handles.json");
        match fs::read_to_string(&path) {
            Ok(s) => {
                let v: Value = serde_json::from_str(&s)
                    .map_err(|e| LodestoneError::Io(format!("handles.json invalid: {e}")))?;
                if v.is_object() { Ok(v) } else { Err(LodestoneError::Io("handles.json is not an object".into())) }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
            Err(e) => Err(io_err(e)),
        }
    }

    fn write_handles(&self, handles: &Value) -> Result<(), LodestoneError> {
        fs::create_dir_all(&self.root).map_err(io_err)?;
        serde_json::to_string_pretty(handles)
            .map_err(|e| LodestoneError::Io(e.to_string()))
            .and_then(|s| fs::write(self.root.join("handles.json"), s).map_err(io_err))
    }

    fn handle_for(handles: &mut Value, card: &str, slug: &str) -> String {
        let obj = handles.as_object_mut().expect("handles object");
        if let Some((k, _)) = obj.iter().find(|(_, v)| {
            v.get("card").and_then(|x| x.as_str()) == Some(card)
                && v.get("slug").and_then(|x| x.as_str()) == Some(slug)
        }) {
            return k.clone();
        }
        let mut n = 1;
        loop {
            let h = format!("@r{n}");
            if !obj.contains_key(&h) {
                obj.insert(h.clone(), json!({"card": card, "slug": slug}));
                return h;
            }
            n += 1;
        }
    }

    fn resolve_handle(handles: &Value, card: &str, input: &str) -> Result<String, LodestoneError> {
        if !input.starts_with("@r") {
            return Ok(input.to_string());
        }
        let Some(v) = handles.get(input) else {
            return Err(LodestoneError::Invalid(format!("unknown handle: {input}")));
        };
        if v.get("card").and_then(|x| x.as_str()) != Some(card) {
            return Err(LodestoneError::Invalid(format!("handle {input} belongs to a different card")));
        }
        v.get("slug")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| LodestoneError::Io(format!("handle {input} has no slug")))
    }

    fn count_revisions(&self, card: &str, slug: &str) -> u64 {
        fs::read_to_string(self.root.join("lodestone-events.jsonl"))
            .unwrap_or_default()
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter(|v| {
                v.get("kind").and_then(|x| x.as_str()) == Some("absorb")
                    && v.get("card").and_then(|x| x.as_str()) == Some(card)
                    && v.get("slug").and_then(|x| x.as_str()) == Some(slug)
            })
            .count() as u64
    }

    pub fn list_cards(&self) -> Result<Vec<String>, LodestoneError> {
        fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) -> std::io::Result<()> {
            if !dir.exists() {
                return Ok(());
            }
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();
                let ty = entry.file_type()?;
                if ty.is_dir() {
                    walk(base, &path, out)?;
                } else if ty.is_file() && path.extension().and_then(|s| s.to_str()) == Some("md") {
                    let rel = path.strip_prefix(base).unwrap_or(&path);
                    out.push(rel.components()
                        .map(|c| c.as_os_str().to_string_lossy().to_string())
                        .collect::<Vec<_>>()
                        .join("/"));
                }
            }
            Ok(())
        }
        let _g = self.lock();
        let mut out = Vec::new();
        walk(&self.root, &self.root, &mut out).map_err(io_err)?;
        out.sort();
        Ok(out)
    }

    // `depth` is the Lodestone CLI vocabulary (lodes/lode/body), NOT Helix's
    // memory layers L0-L3. The two namespaces deliberately do not overlap.
    pub fn read(
        &self,
        card: &str,
        depth: &str,
        slug: Option<&str>,
        anchor: Option<&str>,
    ) -> Result<LodestoneReadOutcome, LodestoneError> {
        let _g = self.lock();
        let (_, text) = self.read_card(card)?;
        let doc = scan(&text);
        let mut handles = self.read_handles()?;
        let slug = match slug {
            Some(s) => Some(Self::resolve_handle(&handles, card.trim(), s)?),
            None => None,
        };
        let depth = depth.trim().to_ascii_lowercase();
        let out = match depth.as_str() {
            "lodes" => project::l0(&doc),
            "lode" => {
                let slug = slug.as_deref().ok_or_else(|| LodestoneError::Invalid("lode needs slug".into()))?;
                project::l1(&doc, slug)
                    .ok_or_else(|| LodestoneError::NotFound(format!("lode not found: {slug}")))?
            }
            "body" => {
                let slug = slug.as_deref().ok_or_else(|| LodestoneError::Invalid("body needs slug".into()))?;
                project::l2(&doc, slug, anchor)
                    .ok_or_else(|| LodestoneError::NotFound(format!("lode or anchor not found: {slug}")))?
            }
            other => return Err(LodestoneError::Invalid(format!("unknown read depth: {other} (use lodes|lode|body)"))),
        };
        let slugs = if depth == "lodes" { doc.lodestones.iter().map(|l| l.slug.clone()).collect() } else { Vec::new() };
        let mut handle_list = Vec::new();
        if depth == "lodes" {
            for l in &doc.lodestones {
                handle_list.push(Self::handle_for(&mut handles, card.trim(), &l.slug));
            }
            self.write_handles(&handles)?;
        }
        Ok(LodestoneReadOutcome { text: out, diagnostics: diag_strings(&doc), slugs, handles: handle_list })
    }

    #[allow(unused_assignments)]
    pub fn apply(&self, req: &LodestoneApplyRequest) -> Result<LodestoneApplyOutcome, LodestoneError> {
        let op = req.op.trim().to_ascii_lowercase();
        let card = req.card.trim().to_string();
        let path = self.card_path(&card)?;
        let _g = self.lock();
        let mut handles = self.read_handles()?;

        let existed = path.exists();
        let mut text = if existed {
            fs::read_to_string(&path).map_err(io_err)?
        } else {
            String::new()
        };
        if !existed && op != "add_lode" {
            return Err(LodestoneError::NotFound(format!("card not found: {card}")));
        }

        let mut audit = String::new();
        let mut effective_topic = req.topic.trim().to_string();
        let mut effective_slug = req.slug.trim().to_string();
        if !effective_slug.is_empty() {
            effective_slug = Self::resolve_handle(&handles, &card, &effective_slug)?;
        }
        let mut op_diags: Vec<String> = Vec::new();

        match op.as_str() {
            "add_lode" => {
                let title = req.title.trim();
                if title.is_empty() {
                    return Err(LodestoneError::Invalid("add_lode needs title".into()));
                }
                let s = slugify(title).ok_or_else(|| LodestoneError::Invalid("title has empty slug".into()))?;
                if scan(&text).lodestones.iter().any(|l| l.slug == s) {
                    return Err(LodestoneError::Conflict(format!("lode already exists: {s}")));
                }
                let r = ops::add_lode(&text, &s, title, &req.text);
                op_diags = r.diagnostics.iter().map(|d| format!("{:?} {}:{} {}", d.severity, d.code, d.line, d.message)).collect();
                if r.diagnostics.iter().any(|d| d.severity == mddag::Severity::Error) {
                    return Err(LodestoneError::Invalid(op_diags.join("; ")));
                }
                text = r.text;
                audit = r.audit;
                effective_slug = s;
            }
            "absorb" => {
                let s = effective_slug.as_str();
                let r = ops::absorb(&text, s, &req.text);
                op_diags = r.diagnostics.iter().map(|d| format!("{:?} {}:{} {}", d.severity, d.code, d.line, d.message)).collect();
                if r.diagnostics.iter().any(|d| d.severity == mddag::Severity::Error) {
                    return Err(LodestoneError::Invalid(op_diags.join("; ")));
                }
                text = r.text;
                audit = r.audit;
            }
            "converge" => {
                let s = effective_slug.as_str();
                let doc = scan(&text);
                let Some(lode) = doc.lodestones.iter().find(|l| l.slug == s) else {
                    return Err(LodestoneError::NotFound(format!("lode not found: {s}")));
                };
                if lode.status != mddag::Status::Draft {
                    return Err(LodestoneError::Conflict(format!("converge requires draft; {s} is {}", lode.status.label())));
                }
                let r = ops::advance_status(&text, s);
                op_diags = r.diagnostics.iter().map(|d| format!("{:?} {}:{} {}", d.severity, d.code, d.line, d.message)).collect();
                if !r.diagnostics.is_empty() {
                    return Err(LodestoneError::Invalid(op_diags.join("; ")));
                }
                text = r.text;
                audit = r.audit;
            }
            "self_sign" => {
                let s = effective_slug.as_str();
                let signer = if req.signer.trim().is_empty() { "helix" } else { req.signer.trim() };
                if signer != "helix" {
                    // A model must not fabricate a human signature. Human co-sign is a
                    // separate action path (not in this first slice).
                    return Err(LodestoneError::Invalid("self_sign signer must be helix".into()));
                }
                let doc = scan(&text);
                let Some(lode) = doc.lodestones.iter().find(|l| l.slug == s) else {
                    return Err(LodestoneError::NotFound(format!("lode not found: {s}")));
                };
                if lode.status != mddag::Status::Converged {
                    return Err(LodestoneError::Conflict(format!("self_sign requires converged; {s} is {}", lode.status.label())));
                }
                let r = ops::advance_status(&text, s);
                op_diags = r.diagnostics.iter().map(|d| format!("{:?} {}:{} {}", d.severity, d.code, d.line, d.message)).collect();
                if !r.diagnostics.is_empty() {
                    return Err(LodestoneError::Invalid(op_diags.join("; ")));
                }
                text = r.text;
                audit = format!("{} signer={} reason={}", r.audit, signer, req.reason.trim());
                effective_slug = s.to_string();
            }
            "compress" => {
                let s = effective_slug.as_str();
                let r = ops::compress(&text, s, &req.text);
                op_diags = r.diagnostics.iter().map(|d| format!("{:?} {}:{} {}", d.severity, d.code, d.line, d.message)).collect();
                if !r.diagnostics.is_empty() {
                    return Err(LodestoneError::Invalid(op_diags.join("; ")));
                }
                text = r.text;
                audit = r.audit;
            }
            "move_pointer" => {
                let topic = Self::resolve_handle(&handles, &card, req.topic.trim())?;
                let topic = topic.as_str();
                let s = effective_slug.as_str();
                if topic.is_empty() || s.is_empty() {
                    return Err(LodestoneError::Invalid("move_pointer needs topic and slug".into()));
                }
                let doc = scan(&text);
                let Some(topic_lode) = doc.lodestones.iter().find(|l| l.slug == topic) else {
                    return Err(LodestoneError::NotFound(format!("topic lode not found: {topic}")));
                };
                let Some(slice_lode) = doc.lodestones.iter().find(|l| l.slug == s) else {
                    return Err(LodestoneError::NotFound(format!("target lode not found: {s}")));
                };
                if topic_lode.slug == slice_lode.slug || slice_lode.status != mddag::Status::Aligned {
                    return Err(LodestoneError::Conflict(format!("pointer target must be an aligned slice: {s}")));
                }
                let mut pointers = self.read_pointers()?;
                if !pointers.is_object() {
                    pointers = json!({});
                }
                let obj = pointers.as_object_mut().unwrap();
                let card_entry = obj.entry(card.clone()).or_insert_with(|| json!({}));
                if !card_entry.is_object() {
                    *card_entry = json!({});
                }
                card_entry.as_object_mut().unwrap().insert(topic.to_string(), json!(s));
                let ppath = self.root.join("pointers.json");
                if self.root.exists() {
                    fs::write(&ppath, serde_json::to_string_pretty(&pointers).map_err(|e| LodestoneError::Io(e.to_string()))?)
                        .map_err(io_err)?;
                } else {
                    return Err(LodestoneError::NotFound("store root missing".into()));
                }
                audit = format!("pointer {topic} -> {s}");
                effective_topic = topic.to_string();
                effective_slug = s.to_string();
            }
            other => return Err(LodestoneError::Invalid(format!("unknown op: {other}"))),
        }

        let after = scan(&text);
        let after_diags = diag_strings(&after);
        if after.diagnostics.iter().any(|d| d.severity == mddag::Severity::Error) {
            return Err(LodestoneError::Invalid(after_diags.join("; ")));
        }

        let handle = Self::handle_for(&mut handles, &card, &effective_slug);
        self.write_handles(&handles)?;
        self.write_text(&path, &text)?;
        let mut event = json!({
            "kind": op,
            "card": card.clone(),
            "slug": effective_slug.clone(),
            "audit": audit,
        });
        if op == "self_sign" {
            event["signer"] = json!(if req.signer.trim().is_empty() { "helix" } else { req.signer.trim() });
            event["reason"] = json!(req.reason);
        }
        if op == "move_pointer" {
            event["topic"] = json!(effective_topic);
        }
        let event_seq = self.append_event(&event)?;
        let accepted_revisions = self.count_revisions(&card, &effective_slug);
        Ok(LodestoneApplyOutcome {
            text,
            audit,
            diagnostics: after_diags,
            event_seq,
            slug: effective_slug,
            handle,
            accepted_revisions,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("helix_lodestone_{}_{}", name, uuid::Uuid::new_v4()));
        let _ = fs::remove_dir_all(&p);
        p
    }

    fn r(card: &str, op: &str) -> LodestoneApplyRequest {
        LodestoneApplyRequest { card: card.to_string(), op: op.to_string(), ..Default::default() }
    }

    #[test]
    fn a_slice_can_be_authored_converged_self_signed_and_addressed() {
        let dir = root("slice");
        let s = LodestoneStore::new(&dir);
        let card = "sessions/coffee.md";
        let mut a = r(card, "add_lode");
        a.title = "话题 番茄炒蛋".into();
        let added_topic = s.apply(&a).unwrap();
        let topic = slugify("话题 番茄炒蛋").unwrap();
        assert_eq!(added_topic.slug, topic, "add_lode returns the resolved slug");
        let mut a = r(card, "add_lode");
        a.title = "片A 先炒蛋还是先炒番茄".into();
        a.text = "## 思考\n先炒蛋或先炒番茄。\n## 结论\n先炒蛋，番茄后下。\n".into();
        let added_slice = s.apply(&a).unwrap();
        let slice = slugify("片A 先炒蛋还是先炒番茄").unwrap();
        assert_eq!(added_slice.slug, slice);

        let lodes = s.read(card, "lodes", None, None).unwrap().text;
        assert!(lodes.contains("片A 先炒蛋还是先炒番茄  [draft]"), "{lodes}");

        // self_sign cannot skip converged.
        let mut sign_draft = r(card, "self_sign");
        sign_draft.slug = slice.clone();
        sign_draft.signer = "helix".into();
        sign_draft.reason = "too early".into();
        assert!(matches!(s.apply(&sign_draft), Err(LodestoneError::Conflict(_))));

        let mut converge = r(card, "converge");
        converge.slug = slice.clone();
        s.apply(&converge).unwrap();
        s.apply(&sign_draft).unwrap();
        let lodes = s.read(card, "lodes", None, None).unwrap().text;
        assert!(lodes.contains("片A 先炒蛋还是先炒番茄  [aligned]"), "{lodes}");
        let events = fs::read_to_string(dir.join("lodestone-events.jsonl")).unwrap();
        assert!(events.contains("\"kind\":\"self_sign\""), "{events}");
        assert!(events.contains("\"signer\":\"helix\""), "{events}");

        let mut compress = r(card, "compress");
        compress.slug = slice.clone();
        compress.text = "先炒蛋，番茄后下。".into();
        s.apply(&compress).unwrap();
        let lode = s.read(card, "lode", Some(&slice), None).unwrap().text;
        assert!(lode.contains("summary: 先炒蛋，番茄后下。"), "{lode}");

        let mut pp = r(card, "move_pointer");
        pp.topic = topic.clone();
        pp.slug = slice.clone();
        s.apply(&pp).unwrap();
        let pointers: Value = serde_json::from_str(&fs::read_to_string(dir.join("pointers.json")).unwrap()).unwrap();
        assert_eq!(pointers[card][topic], json!(slice));
        assert_eq!(s.list_cards().unwrap(), vec![card.to_string()]);

        let body = s.read(card, "body", Some(&slice), None).unwrap().text;
        assert!(body.contains("[全文]"), "{body}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn pointer_requires_an_aligned_target_and_bad_paths_are_refused() {
        let dir = root("pointer");
        let s = LodestoneStore::new(&dir);
        let card = "sessions/coffee.md";
        for title in ["话题 番茄炒蛋", "片B 火候与调味"] {
            let mut a = r(card, "add_lode");
            a.title = title.into();
            s.apply(&a).unwrap();
        }
        let topic = slugify("话题 番茄炒蛋").unwrap();
        let slice = slugify("片B 火候与调味").unwrap();
        let mut pp = r(card, "move_pointer");
        pp.topic = topic;
        pp.slug = slice;
        assert!(matches!(s.apply(&pp), Err(LodestoneError::Conflict(_))));
        let mut bad = r("../escape.md", "add_lode");
        bad.title = "x".into();
        assert!(matches!(s.apply(&bad), Err(LodestoneError::Invalid(_))));
        assert!(matches!(s.read("sessions/missing.md", "lodes", None, None), Err(LodestoneError::NotFound(_))));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn short_handles_alias_lodes_and_are_resolved_across_reopen() {
        let dir = root("handles");
        let s = LodestoneStore::new(&dir);
        let card = "sessions/handle.md";
        let mut a = r(card, "add_lode");
        a.title = "Handle Topic".into();
        let topic = s.apply(&a).unwrap();
        assert!(topic.handle.starts_with("@r"));
        let mut a = r(card, "add_lode");
        a.title = "Handle Slice".into();
        a.text = "## 思考\nx\n## 结论\ny\n".into();
        let slice = s.apply(&a).unwrap();
        assert!(slice.handle.starts_with("@r"), "handle: {}", slice.handle);

        // A model may copy the short handle instead of the long slug.
        let mut a = r(card, "absorb");
        a.slug = slice.handle.clone();
        a.text = "more".into();
        let absorbed = s.apply(&a).unwrap();
        assert_eq!(absorbed.accepted_revisions, 1, "journal-derived accepted revision cue");
        let lodes = s.read(card, "lodes", None, None).unwrap();
        assert_eq!(lodes.handles.len(), lodes.slugs.len());
        assert!(lodes.handles.contains(&slice.handle));
        let lode = s.read(card, "lode", Some(&slice.handle), None).unwrap();
        assert!(lode.text.contains("Handle Slice"), "{}", lode.text);

        let reopened = LodestoneStore::new(&dir);
        assert!(reopened.read(card, "lode", Some(&slice.handle), None).is_ok());
        let mut other = r("sessions/other.md", "add_lode");
        other.title = "Other".into();
        s.apply(&other).unwrap();
        let mut bad = r("sessions/other.md", "absorb");
        bad.slug = slice.handle.clone();
        bad.text = "x".into();
        assert!(matches!(s.apply(&bad), Err(LodestoneError::Invalid(_))));
        assert!(matches!(s.read(card, "lode", Some("@r999"), None), Err(LodestoneError::Invalid(_))));
        let _ = fs::remove_dir_all(&dir);
    }
}
