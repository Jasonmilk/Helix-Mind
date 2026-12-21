//! L2 claim shape and structural phase (ADR-0046, contract v0).
//!
//! Pure in-memory reference implementation: no SQLite/schema migration here.
//! The ledger is the single source; phase/coverage are always folded from it.

use crate::graph::{ContributorRole, ContributorType, HonorStamp};
use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rat { num: i128, den: i128 }

impl Rat {
    pub const ZERO: Self = Self { num: 0, den: 1 };
    pub const ONE: Self = Self { num: 1, den: 1 };
    pub fn new(num: i128, den: i128) -> Result<Self, String> {
        if den == 0 { return Err("RATIONAL_ZERO_DENOMINATOR".into()); }
        let (mut n, mut d) = (num, den);
        if d < 0 { n = -n; d = -d; }
        let g = gcd(n.unsigned_abs(), d.unsigned_abs());
        if g != 0 { n /= g as i128; d /= g as i128; }
        Ok(Self { num: n, den: d })
    }
    pub fn from_i64(n: i64) -> Self { Self { num: n as i128, den: 1 } }
    pub fn parse(s: &str) -> Result<Self, String> {
        let s = s.trim();
        if s.is_empty() { return Err("RATIONAL_EMPTY".into()); }
        let (a, b) = match s.split_once('/') { Some((a,b)) => (a,b), None => (s,"1") };
        let n: i128 = a.trim().parse().map_err(|_| "RATIONAL_INVALID".to_string())?;
        let d: i128 = b.trim().parse().map_err(|_| "RATIONAL_INVALID".to_string())?;
        Self::new(n,d)
    }
    pub fn is_zero(self) -> bool { self.num == 0 }
    fn add(self, o: Self) -> Self { Self::new(self.num*o.den + o.num*self.den, self.den*o.den).expect("valid rationals") }
    fn mul(self, o: Self) -> Self { Self::new(self.num*o.num, self.den*o.den).expect("valid rationals") }
    fn div(self, o: Self) -> Result<Self,String> { if o.is_zero() { return Err("RATIONAL_DIV_ZERO".into()); } Self::new(self.num*o.den, self.den*o.num) }
}
fn gcd(mut a: u128, mut b: u128) -> u128 { while b != 0 { let t = a % b; a = b; b = t; } a }
impl fmt::Display for Rat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 { write!(f,"{}",self.num) } else { write!(f,"{}/{}",self.num,self.den) }
    }
}
impl Serialize for Rat { fn serialize<S: Serializer>(&self, s:S)->Result<S::Ok,S::Error>{ s.serialize_str(&self.to_string()) } }
impl<'de> Deserialize<'de> for Rat {
    fn deserialize<D: Deserializer<'de>>(d:D)->Result<Self,D::Error>{ let s=String::deserialize(d)?; Rat::parse(&s).map_err(serde::de::Error::custom) }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Expr {
    Num { value: Rat },
    Var { name: String },
    Add { args: Vec<Expr> },
    Mul { args: Vec<Expr> },
    Pow { base: Box<Expr>, exp: i32 },
    Neg { arg: Box<Expr> },
}
impl Expr {
    pub fn num(n: i64) -> Self { Expr::Num { value: Rat::from_i64(n) } }
    pub fn var(name: &str) -> Self { Expr::Var { name: name.to_string() } }
    pub fn add(args: Vec<Expr>) -> Self { Expr::Add { args } }
    pub fn mul(args: Vec<Expr>) -> Self { Expr::Mul { args } }
    pub fn pow(base: Expr, exp: i32) -> Self { Expr::Pow { base: Box::new(base), exp } }
    pub fn neg(arg: Expr) -> Self { Expr::Neg { arg: Box::new(arg) } }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Statement { Eq { lhs: Expr, rhs: Expr } }

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Num { value } => write!(f, "{value}"),
            Expr::Var { name } => write!(f, "{name}"),
            Expr::Add { args } => { write!(f, "(")?; for (i,a) in args.iter().enumerate() { if i>0 { write!(f, " + ")?; } write!(f, "{a}")?; } write!(f, ")") }
            Expr::Mul { args } => { write!(f, "(")?; for (i,a) in args.iter().enumerate() { if i>0 { write!(f, " * ")?; } write!(f, "{a}")?; } write!(f, ")") }
            Expr::Pow { base, exp } => write!(f, "({base})^{exp}"),
            Expr::Neg { arg } => write!(f, "-{arg}"),
        }
    }
}
impl fmt::Display for Statement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { let Statement::Eq { lhs, rhs } = self; write!(f, "{lhs} = {rhs}") }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormalStatement { pub grammar_id: String, pub expression: Statement }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlotDef { pub slot_id: String, pub requirement: String }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimKind { Law, Model, Definition, Observation, Derived }
impl ClaimKind { pub fn as_str(self) -> &'static str { match self { Self::Law => "law", Self::Model => "model", Self::Definition => "definition", Self::Observation => "observation", Self::Derived => "derived" } } }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimVersion {
    pub claim_id: String,
    pub version: u32,
    pub name: String,
    #[serde(default)] pub aliases: Vec<String>,
    pub language: String,
    pub claim_kind: ClaimKind,
    pub gloss: String,
    #[serde(default)] pub formal: Option<FormalStatement>,
    #[serde(default)] pub scope: Vec<String>,
    #[serde(default)] pub assumptions: Vec<String>,
    #[serde(default)] pub sources: Vec<String>,
    /// Required for L2: signed HonorStamps (>=1 originator and >=1 registrar).
    #[serde(default)] pub authors: Vec<HonorStamp>,
    #[serde(default)] pub slots: Vec<SlotDef>,
    #[serde(default)] pub retraction_condition: Option<String>,
    #[serde(default)] pub supersedes: Option<u32>,
}

impl ClaimVersion {
    /// Required-field gate. `null`/missing is not a wildcard and never falls back to
    /// claim_id or gloss. A record that fails here is not admitted to the ledger.
    pub fn validate_required(&self) -> Result<(), String> {
        if self.claim_id.trim().is_empty() { return Err("REQUIRED_FIELD_EMPTY: claim_id".into()); }
        if self.version == 0 { return Err("INVALID_VERSION: version must be >= 1".into()); }
        if self.name.trim().is_empty() { return Err("REQUIRED_FIELD_EMPTY: name".into()); }
        if self.language.trim().is_empty() { return Err("REQUIRED_FIELD_EMPTY: language".into()); }
        if self.gloss.trim().is_empty() { return Err("REQUIRED_FIELD_EMPTY: gloss".into()); }
        if self.scope.is_empty() { return Err("REQUIRED_FIELD_EMPTY: scope".into()); }
        if self.slots.is_empty() { return Err("REQUIRED_FIELD_EMPTY: slots".into()); }
        let mut ids = BTreeSet::new();
        for sl in &self.slots {
            if sl.slot_id.trim().is_empty() { return Err("REQUIRED_FIELD_EMPTY: slots[].slot_id".into()); }
            if sl.requirement.trim().is_empty() { return Err("REQUIRED_FIELD_EMPTY: slots[].requirement".into()); }
            if !ids.insert(sl.slot_id.as_str()) { return Err("DUPLICATE_SLOT_ID".into()); }
        }
        if self.retraction_condition.as_deref().is_none_or(|x| x.trim().is_empty()) {
            return Err("REQUIRED_FIELD_MISSING: retraction_condition".into());
        }
        if let Some(f) = &self.formal { if f.grammar_id.trim().is_empty() { return Err("REQUIRED_FIELD_EMPTY: formal.grammar_id".into()); } }
        self.validate_authorship_self_contained()?;
        Ok(())
    }

    /// SHA-256 over canonical JSON of the claim, with every signature and
    /// original_cid blanked. Author metadata (role/name/key/l0_hash) is included.
    pub fn content_cid(&self) -> Result<String, String> {
        let mut clone = self.clone();
        for a in &mut clone.authors { a.signature.clear(); a.original_cid.clear(); }
        let canon = canonical_json_string(&clone)?;
        let mut payload = b"helix-l2-claim-v1\0".to_vec();
        payload.extend_from_slice(canon.as_bytes());
        Ok(format!("sha256:{}", crate::sha256_digest(&payload)))
    }

    pub fn signing_message(&self) -> Result<Vec<u8>, String> {
        let mut msg = b"helix-l2-claim-signature-v1\0".to_vec();
        msg.extend_from_slice(self.content_cid()?.as_bytes());
        Ok(msg)
    }

    /// Mandatory shape + self-contained signature check (uses embedded public keys).
    /// Identity trust (L0 hash -> key, human name -> key) is checked separately by
    /// `SignerDirectory::verify_claim`.
    pub fn validate_authorship_self_contained(&self) -> Result<(), String> {
        if self.authors.is_empty() { return Err("REQUIRED_FIELD_EMPTY: authors".into()); }
        let cid = self.content_cid()?;
        let msg = self.signing_message()?;
        let mut has_originator = false;
        let mut has_registrar = false;
        for a in &self.authors {
            let role = a.contributor_role.ok_or("REQUIRED_FIELD_MISSING: contributor_role")?;
            match role { ContributorRole::Originator => has_originator = true, ContributorRole::Registrar => has_registrar = true, _ => {} }
            if a.contributor_name.trim().is_empty() { return Err("REQUIRED_FIELD_EMPTY: contributor_name".into()); }
            match a.contributor_type {
                ContributorType::Helix => if a.l0_hash.as_deref().is_none_or(|x| x.trim().is_empty()) { return Err("HELIX_L0_HASH_REQUIRED".into()); },
                ContributorType::Human => if a.l0_hash.is_some() { return Err("HUMAN_MUST_NOT_HAVE_L0_HASH".into()); },
                ContributorType::Unknown => return Err("UNKNOWN_CONTRIBUTOR_TYPE".into()),
            }
            if a.original_cid != cid { return Err("ORIGINAL_CID_MISMATCH".into()); }
            let key_hex = a.public_key.as_deref().ok_or("REQUIRED_FIELD_MISSING: public_key")?;
            let vk = parse_verifying_key(key_hex)?;
            let sig_hex = a.signature.trim_start_matches("ed25519:");
            let sig_bytes = hex::decode(sig_hex).map_err(|_| "SIGNATURE_INVALID: malformed hex".to_string())?;
            let sig_arr: [u8; 64] = sig_bytes.try_into().map_err(|_| "SIGNATURE_INVALID: length".to_string())?;
            let sig = Signature::from_bytes(&sig_arr);
            vk.verify_strict(&msg, &sig).map_err(|_| format!("SIGNATURE_INVALID: {}", a.contributor_name))?;
        }
        if !has_originator { return Err("MISSING_ORIGINATOR".into()); }
        if !has_registrar { return Err("MISSING_REGISTRAR".into()); }
        Ok(())
    }

    /// Full authorship check: self-contained signatures + directory binding.
    pub fn validate_authorship(&self, directory: &SignerDirectory) -> Result<(), String> {
        self.validate_authorship_self_contained()?;
        for a in &self.authors {
            let pk = parse_verifying_key(a.public_key.as_deref().ok_or("REQUIRED_FIELD_MISSING: public_key")?)?;
            let registered = match a.contributor_type {
                ContributorType::Helix => directory.helix.get(a.l0_hash.as_deref().ok_or("HELIX_L0_HASH_REQUIRED")?),
                ContributorType::Human => directory.human.get(&a.contributor_name),
                ContributorType::Unknown => None,
            };
            let Some(registered) = registered else { return Err(format!("SIGNER_NOT_REGISTERED: {}", a.contributor_name)); };
            if registered.to_bytes() != pk.to_bytes() { return Err(format!("SIGNER_KEY_MISMATCH: {}", a.contributor_name)); }
        }
        Ok(())
    }
}

fn parse_verifying_key(hex_key: &str) -> Result<VerifyingKey, String> {
    let hex_key = hex_key.strip_prefix("ed25519:").unwrap_or(hex_key);
    let bytes = hex::decode(hex_key).map_err(|_| "PUBLIC_KEY_INVALID: hex".to_string())?;
    let arr: [u8; 32] = bytes.try_into().map_err(|_| "PUBLIC_KEY_INVALID: length".to_string())?;
    VerifyingKey::from_bytes(&arr).map_err(|_| "PUBLIC_KEY_INVALID: curve".to_string())
}
fn canonical_json_string<T: Serialize>(value: &T) -> Result<String, String> {
    fn sort(v: serde_json::Value) -> serde_json::Value {
        match v {
            serde_json::Value::Object(map) => {
                let mut pairs: Vec<_> = map.into_iter().collect();
                pairs.sort_by(|a,b| a.0.cmp(&b.0));
                let mut out = serde_json::Map::new();
                for (k,val) in pairs { out.insert(k, sort(val)); }
                serde_json::Value::Object(out)
            }
            serde_json::Value::Array(a) => serde_json::Value::Array(a.into_iter().map(sort).collect()),
            x => x,
        }
    }
    let v = serde_json::to_value(value).map_err(|e| e.to_string())?;
    serde_json::to_string(&sort(v)).map_err(|e| e.to_string())
}

/// Trusted signer keys. L0 hash is the Helix identity; for humans v0 uses the
/// registered display name (a stable human account id is a later migration).
#[derive(Clone, Debug, Default)]
pub struct SignerDirectory {
    helix: BTreeMap<String, VerifyingKey>,
    human: BTreeMap<String, VerifyingKey>,
}
impl SignerDirectory {
    pub fn register_helix(&mut self, l0_hash: &str, key: VerifyingKey) -> Result<(), String> {
        if l0_hash.trim().is_empty() { return Err("HELIX_L0_HASH_REQUIRED".into()); }
        self.helix.insert(l0_hash.to_string(), key); Ok(())
    }
    pub fn register_human(&mut self, name: &str, key: VerifyingKey) -> Result<(), String> {
        if name.trim().is_empty() { return Err("REQUIRED_FIELD_EMPTY: contributor_name".into()); }
        self.human.insert(name.to_string(), key); Ok(())
    }
    pub fn verify_claim(&self, claim: &ClaimVersion) -> Result<(), String> {
        claim.validate_required()?;
        claim.validate_authorship(self)
    }
    /// Verify an admission signature against the trusted directory. Verifier is a
    /// separate HonorStamp role: not an author, not originator/registrar.
    pub fn verify_admission(&self, edge: &EdgeCandidate, verifier: &HonorStamp) -> Result<(), String> {
        if verifier.contributor_role != Some(ContributorRole::Verifier) { return Err("VERIFIER_ROLE_REQUIRED".into()); }
        if verifier.contributor_name.trim().is_empty() { return Err("REQUIRED_FIELD_EMPTY: verifier.contributor_name".into()); }
        match verifier.contributor_type {
            ContributorType::Helix => if verifier.l0_hash.as_deref().is_none_or(|x| x.trim().is_empty()) { return Err("HELIX_L0_HASH_REQUIRED".into()); },
            ContributorType::Human => if verifier.l0_hash.is_some() { return Err("HUMAN_MUST_NOT_HAVE_L0_HASH".into()); },
            ContributorType::Unknown => return Err("UNKNOWN_CONTRIBUTOR_TYPE".into()),
        }
        let cid = edge_candidate_cid(edge)?;
        if verifier.original_cid != cid { return Err("ADMISSION_ORIGINAL_CID_MISMATCH".into()); }
        let pk = parse_verifying_key(verifier.public_key.as_deref().ok_or("VERIFIER_PUBLIC_KEY_MISSING")?)?;
        let msg = admission_signing_message(edge, verifier)?;
        let sig_hex = verifier.signature.trim_start_matches("ed25519:");
        let sig_bytes = hex::decode(sig_hex).map_err(|_| "ADMISSION_SIGNATURE_INVALID: malformed hex".to_string())?;
        let sig_arr: [u8; 64] = sig_bytes.try_into().map_err(|_| "ADMISSION_SIGNATURE_INVALID: length".to_string())?;
        pk.verify_strict(&msg, &Signature::from_bytes(&sig_arr)).map_err(|_| "ADMISSION_SIGNATURE_INVALID".to_string())?;
        let registered = match verifier.contributor_type {
            ContributorType::Helix => self.helix.get(verifier.l0_hash.as_deref().unwrap_or("")),
            ContributorType::Human => self.human.get(&verifier.contributor_name),
            ContributorType::Unknown => None,
        }.ok_or("VERIFIER_NOT_REGISTERED")?;
        if registered.to_bytes() != pk.to_bytes() { return Err("VERIFIER_KEY_MISMATCH".into()); }
        Ok(())
    }

    /// Verify a signed withdrawal against a concrete edge + reason.
    pub fn verify_withdrawal(&self, edge: &EdgeCandidate, reason: &str, verifier: &HonorStamp) -> Result<(), String> {
        if verifier.contributor_role != Some(ContributorRole::Verifier) { return Err("VERIFIER_ROLE_REQUIRED".into()); }
        if verifier.contributor_name.trim().is_empty() { return Err("REQUIRED_FIELD_EMPTY: verifier.contributor_name".into()); }
        match verifier.contributor_type {
            ContributorType::Helix => if verifier.l0_hash.as_deref().is_none_or(|x| x.trim().is_empty()) { return Err("HELIX_L0_HASH_REQUIRED".into()); },
            ContributorType::Human => if verifier.l0_hash.is_some() { return Err("HUMAN_MUST_NOT_HAVE_L0_HASH".into()); },
            ContributorType::Unknown => return Err("UNKNOWN_CONTRIBUTOR_TYPE".into()),
        }
        let cid = edge_candidate_cid(edge)?;
        if verifier.original_cid != cid { return Err("WITHDRAWAL_ORIGINAL_CID_MISMATCH".into()); }
        let pk = parse_verifying_key(verifier.public_key.as_deref().ok_or("VERIFIER_PUBLIC_KEY_MISSING")?)?;
        let msg = withdrawal_signing_message(edge, reason, verifier)?;
        let sig_hex = verifier.signature.trim_start_matches("ed25519:");
        let sig_bytes = hex::decode(sig_hex).map_err(|_| "WITHDRAWAL_SIGNATURE_INVALID: malformed hex".to_string())?;
        let sig_arr: [u8; 64] = sig_bytes.try_into().map_err(|_| "WITHDRAWAL_SIGNATURE_INVALID: length".to_string())?;
        pk.verify_strict(&msg, &Signature::from_bytes(&sig_arr)).map_err(|_| "WITHDRAWAL_SIGNATURE_INVALID".to_string())?;
        let registered = match verifier.contributor_type {
            ContributorType::Helix => self.helix.get(verifier.l0_hash.as_deref().unwrap_or("")),
            ContributorType::Human => self.human.get(&verifier.contributor_name),
            ContributorType::Unknown => None,
        }.ok_or("VERIFIER_NOT_REGISTERED")?;
        if registered.to_bytes() != pk.to_bytes() { return Err("VERIFIER_KEY_MISMATCH".into()); }
        Ok(())
    }

    /// Sidecar trust file shape: {"helix":[{"l0_hash","public_key"}],"human":[{"name","public_key"}]}
    pub fn from_json(text: &str) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct HelixKey { l0_hash: String, public_key: String }
        #[derive(Deserialize)]
        struct HumanKey { name: String, public_key: String }
        #[derive(Deserialize, Default)]
        struct File { #[serde(default)] helix: Vec<HelixKey>, #[serde(default)] human: Vec<HumanKey> }
        let f: File = serde_json::from_str(text).map_err(|e| format!("SIGNER_DIRECTORY_BAD_JSON: {e}"))?;
        let mut d = Self::default();
        for h in f.helix { d.register_helix(&h.l0_hash, parse_verifying_key(&h.public_key)?)?; }
        for h in f.human { d.register_human(&h.name, parse_verifying_key(&h.public_key)?)?; }
        Ok(d)
    }
    pub fn to_json(&self) -> Result<String, String> {
        #[derive(Serialize)]
        struct HelixKey { l0_hash: String, public_key: String }
        #[derive(Serialize)]
        struct HumanKey { name: String, public_key: String }
        #[derive(Serialize)]
        struct File { helix: Vec<HelixKey>, human: Vec<HumanKey> }
        let f = File {
            helix: self.helix.iter().map(|(k, v)| HelixKey { l0_hash: k.clone(), public_key: hex::encode(v.to_bytes()) }).collect(),
            human: self.human.iter().map(|(k, v)| HumanKey { name: k.clone(), public_key: hex::encode(v.to_bytes()) }).collect(),
        };
        serde_json::to_string(&f).map_err(|e| e.to_string())
    }
}
impl SourceRecord {
    pub fn validate_required(&self) -> Result<(), String> {
        for (f, v) in [("source_id", &self.source_id), ("url", &self.url), ("fetched_at", &self.fetched_at),
            ("content_hash", &self.content_hash), ("excerpt", &self.excerpt), ("source_class", &self.source_class)] {
            if v.trim().is_empty() { return Err(format!("REQUIRED_FIELD_EMPTY: {f}")); }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceRecord {
    pub source_id: String,
    pub url: String,
    #[serde(default)] pub permanent_ref: Option<String>,
    pub fetched_at: String,
    pub content_hash: String,
    pub excerpt: String,
    pub source_class: String,
    #[serde(default)] pub license: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolDef {
    pub symbol: String,
    #[serde(default)] pub aliases: Vec<String>,
    pub meaning: String,
    pub dimension: [i32; 6],
    pub unit: String,
}

#[derive(Clone, Debug)]
pub struct SymbolTable {
    defs: BTreeMap<String, SymbolDef>,
    alias: BTreeMap<String, String>,
}
impl SymbolTable {
    pub fn new(defs: Vec<SymbolDef>) -> Result<Self, String> {
        let mut out = Self { defs: BTreeMap::new(), alias: BTreeMap::new() };
        let mut names = BTreeSet::new();
        for d in defs {
            if d.symbol.is_empty() || !names.insert(d.symbol.clone()) { return Err("SYMBOL_DUPLICATE".into()); }
            for a in &d.aliases {
                if a.is_empty() || !names.insert(a.clone()) { return Err("SYMBOL_ALIAS_CONFLICT".into()); }
                out.alias.insert(a.clone(), d.symbol.clone());
            }
            out.defs.insert(d.symbol.clone(), d);
        }
        Ok(out)
    }
    pub fn resolve_name(&self, name: &str) -> Result<String, String> {
        if let Some(c) = self.alias.get(name) { return Ok(c.clone()); }
        if self.defs.contains_key(name) { return Ok(name.to_string()); }
        Err(format!("ALIAS_UNKNOWN: {name}"))
    }
    fn resolve_expr(&self, e: &Expr) -> Result<Expr, String> {
        match e {
            Expr::Var { name } => Ok(Expr::Var { name: self.resolve_name(name)? }),
            Expr::Num { .. } => Ok(e.clone()),
            Expr::Neg { arg } => Ok(Expr::neg(self.resolve_expr(arg)?)),
            Expr::Add { args } => Ok(Expr::add(args.iter().map(|a| self.resolve_expr(a)).collect::<Result<_,_>>()?)),
            Expr::Mul { args } => Ok(Expr::mul(args.iter().map(|a| self.resolve_expr(a)).collect::<Result<_,_>>()?)),
            Expr::Pow { base, exp } => Ok(Expr::pow(self.resolve_expr(base)?, *exp)),
        }
    }
    fn dim(&self, e: &Expr) -> Result<[i32; 6], String> {
        match e {
            Expr::Num { .. } => Ok([0; 6]),
            Expr::Var { name } => self.defs.get(name).map(|d| d.dimension).ok_or_else(|| format!("SYMBOL_UNKNOWN: {name}")),
            Expr::Neg { arg } => self.dim(arg),
            Expr::Pow { base, exp } => Ok(self.dim(base)?.map(|x| x * exp)),
            Expr::Add { args } => {
                if args.is_empty() { return Err("INVALID_EXPR: empty add".into()); }
                let first = self.dim(&args[0])?;
                for a in &args[1..] { if self.dim(a)? != first { return Err("DIM_MISMATCH".into()); } }
                Ok(first)
            }
            Expr::Mul { args } => {
                if args.is_empty() { return Err("INVALID_EXPR: empty mul".into()); }
                let mut out = [0; 6];
                for a in args { let d = self.dim(a)?; for i in 0..6 { out[i] += d[i]; } }
                Ok(out)
            }
        }
    }
}

fn resolve_statement(s: &Statement, t: &SymbolTable) -> Result<Statement, String> {
    let Statement::Eq { lhs, rhs } = s;
    Ok(Statement::Eq { lhs: t.resolve_expr(lhs)?, rhs: t.resolve_expr(rhs)? })
}
fn check_statement(s: &Statement, t: &SymbolTable) -> Result<(), String> {
    let Statement::Eq { lhs, rhs } = s;
    if t.dim(lhs)? != t.dim(rhs)? { return Err("DIM_MISMATCH".into()); }
    Ok(())
}

type Monomial = Vec<(String, u32)>;
type Poly = BTreeMap<Monomial, Rat>;

fn mono_mul(a: &Monomial, b: &Monomial) -> Monomial {
    let mut m: BTreeMap<String, u32> = a.iter().cloned().collect();
    for (v, e) in b { *m.entry(v.clone()).or_default() += e; }
    m.into_iter().filter(|(_,e)| *e > 0).collect()
}
fn poly_add(a: Poly, b: &Poly) -> Poly {
    let mut out = a;
    for (m,c) in b { let v = out.get(m).copied().unwrap_or(Rat::ZERO).add(*c); if v.is_zero() { out.remove(m); } else { out.insert(m.clone(), v); } }
    out
}
fn poly_scale(p: &Poly, c: Rat) -> Poly { if c.is_zero() { return Poly::new(); } p.iter().map(|(m,x)| (m.clone(), x.mul(c))).collect() }
fn poly_mul(a: &Poly, b: &Poly) -> Poly {
    let mut out = Poly::new();
    for (ma,ca) in a { for (mb,cb) in b { let m = mono_mul(ma,mb); let s = ca.mul(*cb); let v = out.get(&m).copied().unwrap_or(Rat::ZERO).add(s); if v.is_zero() { out.remove(&m); } else { out.insert(m, v); } } }
    out
}
fn poly_from_expr(e: &Expr) -> Result<Poly, String> {
    match e {
        Expr::Num { value } => Ok(if value.is_zero() { Poly::new() } else { Poly::from([(Vec::new(), *value)]) }),
        Expr::Var { name } => Ok(Poly::from([(vec![(name.clone(), 1)], Rat::ONE)])),
        Expr::Neg { arg } => Ok(poly_scale(&poly_from_expr(arg)?, Rat::new(-1,1)?)),
        Expr::Add { args } => { if args.is_empty() { return Err("INVALID_EXPR: empty add".into()); } let mut p=Poly::new(); for a in args { p=poly_add(p,&poly_from_expr(a)?); } Ok(p) }
        Expr::Mul { args } => { if args.is_empty() { return Err("INVALID_EXPR: empty mul".into()); } let mut p=Poly::from([(Vec::new(), Rat::ONE)]); for a in args { p=poly_mul(&p,&poly_from_expr(a)?); } Ok(p) }
        Expr::Pow { base, exp } => { if *exp < 0 { return Err("NON_POLYNOMIAL_SCOPE: negative exponent".into()); } let b=poly_from_expr(base)?; let mut out=Poly::from([(Vec::new(),Rat::ONE)]); for _ in 0..*exp { out=poly_mul(&out,&b); } Ok(out) }
    }
}
fn poly_parts(s: &Statement, t: &SymbolTable) -> Result<Poly, String> {
    let Statement::Eq { lhs, rhs } = s;
    let l = poly_from_expr(&t.resolve_expr(lhs)?)?;
    let r = poly_from_expr(&t.resolve_expr(rhs)?)?;
    Ok(poly_add(l, &poly_scale(&r, Rat::new(-1,1)?)))
}
fn scalar_multiple(target: &Poly, source: &Poly) -> bool {
    if target.is_empty() || source.is_empty() || target.len() != source.len() { return false; }
    if !target.keys().all(|m| source.contains_key(m)) { return false; }
    let Some(tk) = target.keys().next() else { return false; };
    let Some(sk) = source.keys().next() else { return false; };
    let Ok(k) = target[tk].div(source[sk]) else { return false; };
    target.iter().all(|(m,c)| source.get(m).is_some_and(|s| s.mul(k) == *c))
}

/// Verify one algebraic derivation certificate (`f = Σ q_i * p_i`).
/// Returns the indices of premises with non-zero multipliers.
pub fn check_derivation(
    premises: &[&ClaimVersion],
    target: &ClaimVersion,
    certificate: &[Expr],
    symbols: &SymbolTable,
) -> Result<Vec<usize>, String> {
    if premises.len() < 2 { return Err("SINGLE_SOURCE_NOT_DERIVATION".into()); }
    if certificate.len() != premises.len() { return Err("NO_CERTIFICATE".into()); }
    let mut ids = BTreeSet::new();
    for p in premises { if !ids.insert(p.claim_id.clone()) { return Err("REPEATED_PREMISE".into()); } }
    let tf = target.formal.as_ref().ok_or("SOURCE_NOT_FORMALIZED")?;
    if tf.grammar_id != "algebra-v0" { return Err("UNKNOWN_GRAMMAR".into()); }
    let ts = resolve_statement(&tf.expression, symbols)?;
    check_statement(&ts, symbols)?;
    let f = poly_parts(&ts, symbols)?;
    let mut ps = Vec::with_capacity(premises.len());
    for p in premises {
        let pf = p.formal.as_ref().ok_or("SOURCE_NOT_FORMALIZED")?;
        if pf.grammar_id != "algebra-v0" { return Err("UNKNOWN_GRAMMAR".into()); }
        let st = resolve_statement(&pf.expression, symbols)?;
        check_statement(&st, symbols)?;
        if !target.scope.iter().all(|x| p.scope.contains(x)) { return Err("SCOPE_CLASH".into()); }
        let poly = poly_parts(&st, symbols)?;
        if scalar_multiple(&f, &poly) { return Err("SELF_DERIVATION".into()); }
        ps.push(poly);
    }
    let mut total = Poly::new();
    let mut used = Vec::new();
    for (i, q) in certificate.iter().enumerate() {
        let r = symbols.resolve_expr(q)?;
        let qp = poly_from_expr(&r)?;
        if !qp.is_empty() { used.push(i); }
        total = poly_add(total, &poly_mul(&qp, &ps[i]));
    }
    if used.len() < 2 { return Err("SINGLE_SOURCE_NOT_DERIVATION".into()); }
    if total != f { return Err("NO_DERIVATION".into()); }
    Ok(used)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind { Source, Derivation, Empirical }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PremiseRef { pub claim_id: String, pub version: u32, pub slot_id: String }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EdgeCandidate {
    pub edge_id: String,
    pub target_claim_id: String,
    pub target_version: u32,
    pub target_slot_id: String,
    pub kind: EvidenceKind,
    pub source_ref: String,
    #[serde(default)] pub premises: Vec<PremiseRef>,
}

/// Content CID for an edge candidate. Signature/admission binds this exact claim
/// target, slot, evidence kind, source ref and premises.
pub fn edge_candidate_cid(edge: &EdgeCandidate) -> Result<String, String> {
    let canon = canonical_json_string(edge)?;
    let mut payload = b"helix-l2-edge-v1\0".to_vec();
    payload.extend_from_slice(canon.as_bytes());
    Ok(format!("sha256:{}", crate::sha256_digest(&payload)))
}

/// Bytes a verifier signs. Binds both the edge candidate and the verifier's
/// public HonorStamp metadata (signature/original_cid blanked).
pub fn admission_signing_message(edge: &EdgeCandidate, verifier: &HonorStamp) -> Result<Vec<u8>, String> {
    let cid = edge_candidate_cid(edge)?;
    let mut meta = verifier.clone();
    meta.signature.clear(); meta.original_cid.clear();
    let m = canonical_json_string(&meta)?;
    let mut msg = b"helix-l2-admission-v1\0".to_vec();
    msg.extend_from_slice(cid.as_bytes()); msg.push(0); msg.extend_from_slice(m.as_bytes());
    Ok(msg)
}

/// Signed withdrawal message: binds the exact edge CID (including its original
/// admission target) and the reason, plus verifier metadata.
pub fn withdrawal_signing_message(edge: &EdgeCandidate, reason: &str, verifier: &HonorStamp) -> Result<Vec<u8>, String> {
    let cid = edge_candidate_cid(edge)?;
    let mut meta = verifier.clone(); meta.signature.clear(); meta.original_cid.clear();
    let m = canonical_json_string(&meta)?;
    let mut msg = b"helix-l2-withdraw-v1\0".to_vec();
    msg.extend_from_slice(cid.as_bytes()); msg.push(0); msg.extend_from_slice(reason.as_bytes()); msg.push(0); msg.extend_from_slice(m.as_bytes());
    Ok(msg)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClaimEvent {
    Claim(ClaimVersion),
    Symbol(SymbolDef),
    Source(SourceRecord),
    Edge(EdgeCandidate),
    Admit { edge_id: String, actor: String },
    AdmitSigned { edge_id: String, verifier: HonorStamp },
    Withdraw { edge_id: String, reason: String },
    WithdrawSigned { edge_id: String, reason: String, verifier: HonorStamp },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClaimPhase { Liquid, Crystal }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UseClass { Candidate, AssumptionOnly, Citable }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhaseView {
    pub claim_id: String,
    pub version: u32,
    pub total_slots: usize,
    pub supported_slots: Vec<String>,
    pub phase: ClaimPhase,
    pub use_class: UseClass,
    pub unformalized: bool,
}

/// Read-only projection for search/list/context injection (progressive disclosure).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimCard {
    pub claim_id: String,
    pub version: u32,
    pub name: String,
    pub aliases: Vec<String>,
    pub language: String,
    pub claim_kind: ClaimKind,
    pub gloss: String,
    pub formal: Option<FormalStatement>,
    pub scope: Vec<String>,
    pub assumptions: Vec<String>,
    pub sources: Vec<String>,
    pub phase: ClaimPhase,
    pub use_class: UseClass,
    pub supported: usize,
    pub total: usize,
    pub originators: Vec<String>,
    pub registrars: Vec<String>,
    pub content_cid: String,
}

fn card_from_claim(cv: &ClaimVersion, pv: &PhaseView) -> ClaimCard {
    ClaimCard {
        claim_id: cv.claim_id.clone(), version: cv.version, name: cv.name.clone(), aliases: cv.aliases.clone(),
        language: cv.language.clone(), claim_kind: cv.claim_kind, gloss: cv.gloss.clone(), formal: cv.formal.clone(), scope: cv.scope.clone(), assumptions: cv.assumptions.clone(), sources: cv.sources.clone(),
        phase: pv.phase, use_class: pv.use_class, supported: pv.supported_slots.len(), total: pv.total_slots,
        originators: cv.authors.iter().filter(|a| a.contributor_role == Some(ContributorRole::Originator)).map(|a| a.contributor_name.clone()).collect(),
        registrars: cv.authors.iter().filter(|a| a.contributor_role == Some(ContributorRole::Registrar)).map(|a| a.contributor_name.clone()).collect(),
        content_cid: cv.content_cid().unwrap_or_default(),
    }
}
fn searchable_text(cv: &ClaimVersion) -> String {
    let mut s = format!("{} {} {}", cv.name, cv.gloss, cv.aliases.join(" "));
    for sc in &cv.scope { s.push(' '); s.push_str(sc); }
    if let Some(f) = &cv.formal { if let Ok(j) = serde_json::to_string(f) { s.push(' '); s.push_str(&j); } }
    s.to_lowercase()
}

/// A memory-derived observation awaiting human review. This is deliberately NOT
/// a `ClaimVersion`: it has no authors/signatures and never enters the claim
/// ledger, so it cannot be Citable or used as a derivation premise.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObservationProposal {
    pub proposal_id: String,
    pub memory_node_id: String,
    pub source_session: Option<String>,
    pub speaker: Option<String>,
    pub observed_at: Option<String>,
    pub excerpt: String,
    pub name: String,
    pub gloss: String,
    pub claim_kind: ClaimKind,
    pub formal: Option<FormalStatement>,
    pub scope: Vec<String>,
    pub assumptions: Vec<String>,
    pub status: String,
    pub created_at: String,
    pub proposer: String,
}

#[derive(Clone, Debug, Default)]
pub struct ClaimLedger { events: Vec<ClaimEvent>, signers: SignerDirectory }

impl ClaimLedger {
    pub fn with_directory(d: SignerDirectory) -> Self { Self { events: Vec::new(), signers: d } }
    pub fn events(&self) -> &[ClaimEvent] { &self.events }
    /// Rebuild a ledger from ordered, persisted events. Every claim is re-validated
    /// against the supplied trusted signer directory; no stored phase is trusted.
    pub fn replay(events: &[ClaimEvent], directory: SignerDirectory) -> Result<Self, String> {
        let mut l = Self::with_directory(directory);
        for e in events {
            match e {
                ClaimEvent::Claim(c) => l.add_claim(c.clone())?,
                ClaimEvent::Symbol(s) => l.add_symbol(s.clone()),
                ClaimEvent::Source(s) => l.add_source(s.clone())?,
                ClaimEvent::Edge(e) => l.add_edge(e.clone()),
                ClaimEvent::Admit { edge_id, actor } => l.admit(edge_id, actor),
                ClaimEvent::AdmitSigned { edge_id, verifier } => l.admit_signed(edge_id, verifier.clone())?,
                ClaimEvent::Withdraw { edge_id, reason } => l.withdraw(edge_id, reason),
                ClaimEvent::WithdrawSigned { edge_id, reason, verifier } => l.withdraw_signed(edge_id, reason, verifier.clone())?,
            }
        }
        Ok(l)
    }
    fn claim_version(&self, id: &str, version: u32) -> Option<&ClaimVersion> {
        self.events.iter().find_map(|e| match e { ClaimEvent::Claim(c) if c.claim_id == id && c.version == version => Some(c), _ => None })
    }
    pub fn add_claim(&mut self, c: ClaimVersion) -> Result<(), String> {
        self.signers.verify_claim(&c)?;
        if let Some(prev) = c.supersedes {
            let old = self.claim_version(&c.claim_id, prev).ok_or("SUPERSEDES_NOT_FOUND")?;
            for a in &old.authors {
                let preserved = c.authors.iter().any(|n| n.contributor_type == a.contributor_type
                    && n.contributor_role == a.contributor_role
                    && n.contributor_name == a.contributor_name
                    && n.l0_hash == a.l0_hash && n.public_key == a.public_key);
                if !preserved { return Err(format!("SUPERSEDED_AUTHOR_REMOVED: {}", a.contributor_name)); }
            }
        }
        self.events.push(ClaimEvent::Claim(c)); Ok(())
    }
    pub fn add_source(&mut self, s: SourceRecord) -> Result<(), String> { s.validate_required()?; self.events.push(ClaimEvent::Source(s)); Ok(()) }
    pub fn add_symbol(&mut self, s: SymbolDef) { self.events.push(ClaimEvent::Symbol(s)); }
    pub fn add_edge(&mut self, e: EdgeCandidate) { self.events.push(ClaimEvent::Edge(e)); }
    pub fn admit(&mut self, edge_id: &str, actor: &str) { self.events.push(ClaimEvent::Admit { edge_id: edge_id.to_string(), actor: actor.to_string() }); }
    /// Verifier-signed admission: the signature binds this exact EdgeCandidate.
    pub fn admit_signed(&mut self, edge_id: &str, verifier: HonorStamp) -> Result<(), String> {
        let edge = self.events.iter().find_map(|e| match e { ClaimEvent::Edge(x) if x.edge_id == edge_id => Some(x.clone()), _ => None }).ok_or("EDGE_NOT_FOUND")?;
        self.signers.verify_admission(&edge, &verifier)?;
        self.events.push(ClaimEvent::AdmitSigned { edge_id: edge_id.to_string(), verifier });
        Ok(())
    }
    pub fn withdraw(&mut self, edge_id: &str, reason: &str) { self.events.push(ClaimEvent::Withdraw { edge_id: edge_id.to_string(), reason: reason.to_string() }); }
    /// Verifier-signed withdrawal: signature binds the existing edge candidate + reason.
    pub fn withdraw_signed(&mut self, edge_id: &str, reason: &str, verifier: HonorStamp) -> Result<(), String> {
        let edge = self.events.iter().find_map(|e| match e { ClaimEvent::Edge(x) if x.edge_id == edge_id => Some(x.clone()), _ => None }).ok_or("EDGE_NOT_FOUND")?;
        self.signers.verify_withdrawal(&edge, reason, &verifier)?;
        self.events.push(ClaimEvent::WithdrawSigned { edge_id: edge_id.to_string(), reason: reason.to_string(), verifier });
        Ok(())
    }

    fn latest_claim(&self, id: &str) -> Option<&ClaimVersion> {
        self.events.iter().filter_map(|e| match e { ClaimEvent::Claim(c) if c.claim_id == id => Some(c), _ => None })
            .max_by_key(|c| c.version)
    }
    fn has_source(&self, id: &str) -> bool {
        self.events.iter().any(|e| matches!(e, ClaimEvent::Source(s) if s.source_id == id))
    }
    fn edge_is_admitted(&self, edge_id: &str) -> bool {
        self.events.iter().any(|e| match e {
            ClaimEvent::Admit { edge_id: x, .. } | ClaimEvent::AdmitSigned { edge_id: x, .. } => x == edge_id,
            _ => false,
        })
    }
    fn edge_is_withdrawn(&self, edge_id: &str) -> bool {
        self.events.iter().any(|e| match e {
            ClaimEvent::Withdraw { edge_id: x, .. } | ClaimEvent::WithdrawSigned { edge_id: x, .. } => x == edge_id,
            _ => false,
        })
    }

    fn phase_inner(
        &self,
        claim_id: &str,
        cache: &mut BTreeMap<(String, u32), PhaseView>,
        visiting: &mut BTreeSet<(String, u32)>,
    ) -> Result<PhaseView, String> {
        let cv = self.latest_claim(claim_id).ok_or_else(|| format!("CLAIM_NOT_FOUND: {claim_id}"))?.clone();
        let key = (cv.claim_id.clone(), cv.version);
        if let Some(v) = cache.get(&key) { return Ok(v.clone()); }
        if !visiting.insert(key.clone()) { return Err("CLAIM_CYCLE".into()); }
        if cv.slots.is_empty() { return Err("EMPTY_SLOTS".into()); }
        let mut covered = BTreeSet::new();
        for e in self.events.iter().filter_map(|e| match e { ClaimEvent::Edge(x) => Some(x), _ => None }) {
            if e.target_claim_id != cv.claim_id || e.target_version != cv.version { continue; }
            if !self.edge_is_admitted(&e.edge_id) || self.edge_is_withdrawn(&e.edge_id) { continue; }
            if !cv.slots.iter().any(|s| s.slot_id == e.target_slot_id) { continue; }
            let ok = match e.kind {
                EvidenceKind::Source | EvidenceKind::Empirical => self.has_source(&e.source_ref),
                EvidenceKind::Derivation => {
                    let mut all = true;
                    for p in &e.premises {
                        match self.phase_inner(&p.claim_id, cache, visiting) {
                            Ok(v) => if v.version != p.version || v.phase != ClaimPhase::Crystal || !v.supported_slots.contains(&p.slot_id) { all = false; break; },
                            Err(x) if x == "CLAIM_CYCLE" => { all = false; break; }
                            Err(x) => return Err(x),
                        }
                    }
                    all
                }
            };
            if ok { covered.insert(e.target_slot_id.clone()); }
        }
        visiting.remove(&key);
        let total = cv.slots.len();
        let supported = covered.len();
        let formal = cv.formal.is_some();
        let phase = if formal && supported == total { ClaimPhase::Crystal } else { ClaimPhase::Liquid };
        let use_class = if !formal || supported == 0 { UseClass::Candidate }
            else if supported == total { UseClass::Citable } else { UseClass::AssumptionOnly };
        let v = PhaseView { claim_id: cv.claim_id, version: cv.version, total_slots: total,
            supported_slots: covered.into_iter().collect(), phase, use_class, unformalized: !formal };
        cache.insert(key, v.clone());
        Ok(v)
    }

    pub fn phase(&self, claim_id: &str) -> Result<PhaseView, String> {
        let mut cache = BTreeMap::new();
        let mut visiting = BTreeSet::new();
        self.phase_inner(claim_id, &mut cache, &mut visiting)
    }

    /// Latest claim version by id, for read helpers. Never expose a stored phase.
    pub fn get_claim(&self, claim_id: &str) -> Option<&ClaimVersion> { self.latest_claim(claim_id) }
    pub fn claim_ids(&self) -> Vec<String> {
        let mut ids = BTreeSet::new();
        for e in &self.events { if let ClaimEvent::Claim(c) = e { ids.insert(c.claim_id.clone()); } }
        ids.into_iter().collect()
    }

    /// Progressive-disclosure search over name/aliases/gloss/scope/formula tokens.
    /// By default only Citable cards are returned; candidates/colloids require
    /// `include_non_citable=true`. Returns `[]` on no match, never a synthetic claim.
    pub fn search_cards(&self, query: &str, include_non_citable: bool, limit: usize) -> Result<Vec<ClaimCard>, String> {
        let q = query.trim().to_lowercase();
        let mut out = Vec::new();
        for id in self.claim_ids() {
            let pv = self.phase(&id)?;
            if !include_non_citable && pv.use_class != UseClass::Citable { continue; }
            let cv = self.latest_claim(&id).ok_or("CLAIM_NOT_FOUND")?;
            if !q.is_empty() {
                let hay = searchable_text(cv);
                let name_hit = !cv.name.trim().is_empty() && q.contains(&cv.name.to_lowercase());
                let alias_hit = cv.aliases.iter().any(|a| !a.trim().is_empty() && q.contains(&a.to_lowercase()));
                if !hay.contains(&q) && !name_hit && !alias_hit { continue; }
            }
            out.push(card_from_claim(cv, &pv));
        }
        if limit > 0 { out.truncate(limit); }
        Ok(out)
    }
    /// Build the trustworthy symbol/dimension table from ledger SymbolDef events.
    pub fn symbol_table(&self) -> Result<SymbolTable, String> {
        let defs: Vec<SymbolDef> = self.events.iter().filter_map(|e| match e { ClaimEvent::Symbol(s) => Some(s.clone()), _ => None }).collect();
        SymbolTable::new(defs)
    }

    /// Verify an algebraic derivation certificate. Read-only: premises must be
    /// current Crystal claims with their referenced slots covered. Target may be any
    /// current claim version; this never writes a derivation edge or phase.
    pub fn verify_derivation(&self, premises: &[PremiseRef], target_claim_id: &str, target_slot_id: &str, certificate: &[Expr]) -> Result<Vec<usize>, String> {
        let table = self.symbol_table()?;
        let mut pcs: Vec<&ClaimVersion> = Vec::new();
        for p in premises {
            let pv = self.phase(&p.claim_id)?;
            let cv = self.latest_claim(&p.claim_id).ok_or_else(|| format!("PREMISE_NOT_FOUND: {}", p.claim_id))?;
            if pv.version != p.version { return Err(format!("STALE_PREMISE_VERSION: {}", p.claim_id)); }
            if pv.phase != ClaimPhase::Crystal { return Err(format!("PREMISE_NOT_CRYSTAL: {}", p.claim_id)); }
            if !pv.supported_slots.contains(&p.slot_id) { return Err(format!("PREMISE_SLOT_NOT_COVERED: {}@{}", p.claim_id, p.slot_id)); }
            pcs.push(cv);
        }
        let target = self.latest_claim(target_claim_id).ok_or_else(|| format!("TARGET_NOT_FOUND: {target_claim_id}"))?;
        if !target.slots.iter().any(|s| s.slot_id == target_slot_id) { return Err("TARGET_SLOT_NOT_FOUND".into()); }
        check_derivation(&pcs, target, certificate, &table)
    }

    pub fn claim_card(&self, claim_id: &str) -> Result<ClaimCard, String> {
        let pv = self.phase(claim_id)?;
        let cv = self.latest_claim(claim_id).ok_or("CLAIM_NOT_FOUND")?;
        Ok(card_from_claim(cv, &pv))
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::EvidenceType;
    use chrono::{DateTime, Utc};
    use ed25519_dalek::{Signer, SigningKey};

    fn sym(name: &str, aliases: &[&str], dim: [i32; 6]) -> SymbolDef {
        SymbolDef { symbol: name.into(), aliases: aliases.iter().map(|s| s.to_string()).collect(),
            meaning: name.into(), dimension: dim, unit: String::new() }
    }
    fn symbols() -> SymbolTable {
        let e = [1, 2, -2, 0, 0, 0];
        let p = [1, -1, -2, 0, 0, 0];
        let v = [0, 3, 0, 0, 0, 0];
        SymbolTable::new(vec![
            sym("dU", &[], e), sym("Q", &[], e), sym("W", &[], e),
            sym("P", &["p"], p), sym("V1", &["v1"], v), sym("V2", &["v2"], v),
            sym("t", &[], [0, 0, 1, 0, 0, 0]),
        ]).unwrap()
    }
    fn eq(lhs: Expr, rhs: Expr) -> FormalStatement {
        FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq { lhs, rhs } }
    }
    fn slot(id: &str) -> SlotDef { SlotDef { slot_id: id.into(), requirement: "source".into() } }
    fn human_key() -> SigningKey { SigningKey::from_bytes(&[11u8; 32]) }
    fn helix_key() -> SigningKey { SigningKey::from_bytes(&[22u8; 32]) }
    fn test_time() -> DateTime<Utc> { DateTime::parse_from_rfc3339("2026-12-21T00:00:00Z").unwrap().with_timezone(&Utc) }
    fn author_stamp(name: &str, kind: ContributorType, role: ContributorRole, l0: Option<&str>, key: &SigningKey) -> HonorStamp {
        HonorStamp { contributor_name: name.into(), contributor_type: kind, l0_hash: l0.map(|s| s.to_string()),
            contributor_role: Some(role), public_key: Some(hex::encode(key.verifying_key().to_bytes())),
            evidence_type: EvidenceType::HumanCitation, citation: None, timestamp: test_time(),
            original_cid: String::new(), signature: String::new() }
    }
    fn sign_claim(mut c: ClaimVersion) -> ClaimVersion {
        let msg = c.signing_message().unwrap();
        let cid = c.content_cid().unwrap();
        for a in &mut c.authors {
            let key = if a.contributor_type == ContributorType::Helix { helix_key() } else { human_key() };
            a.original_cid = cid.clone();
            a.signature = hex::encode(key.sign(&msg).to_bytes());
        }
        c
    }
    fn test_directory() -> SignerDirectory {
        let mut d = SignerDirectory::default();
        d.register_human("Jason", human_key().verifying_key()).unwrap();
        d.register_helix("l0:test-dash", helix_key().verifying_key()).unwrap();
        d
    }
    fn test_ledger() -> ClaimLedger { ClaimLedger::with_directory(test_directory()) }
    fn claim(id: &str, formal: Option<FormalStatement>, scope: &[&str], slots: &[&str]) -> ClaimVersion {
        let mut c = ClaimVersion { claim_id: id.into(), version: 1, name: id.into(), aliases: vec![], language: "zh".into(), claim_kind: ClaimKind::Law, gloss: id.into(), formal,
            scope: scope.iter().map(|s| s.to_string()).collect(), assumptions: vec![], sources: vec![], authors: vec![],
            slots: slots.iter().map(|s| slot(s)).collect(), retraction_condition: Some("when contradicted by a newer admitted claim".into()), supersedes: None };
        c.authors = vec![
            author_stamp("Jason", ContributorType::Human, ContributorRole::Originator, None, &human_key()),
            author_stamp("Helix 7th Dash", ContributorType::Helix, ContributorRole::Registrar, Some("l0:test-dash"), &helix_key()),
        ];
        sign_claim(c)
    }
    fn source(id: &str) -> SourceRecord {
        SourceRecord { source_id: id.into(), url: "https://example.invalid/x".into(), permanent_ref: Some("oldid:1".into()),
            fetched_at: "2026-12-21T00:00:00Z".into(), content_hash: "sha256:test".into(), excerpt: "x".into(),
            source_class: "primary".into(), license: None }
    }
    fn src_edge(id: &str, target: &ClaimVersion, slot: &str, source_id: &str) -> EdgeCandidate {
        EdgeCandidate { edge_id: id.into(), target_claim_id: target.claim_id.clone(), target_version: target.version,
            target_slot_id: slot.into(), kind: EvidenceKind::Source, source_ref: source_id.into(), premises: vec![] }
    }
    fn deriv_edge(id: &str, target: &ClaimVersion, slot: &str, p: &[(&ClaimVersion, &str)]) -> EdgeCandidate {
        EdgeCandidate { edge_id: id.into(), target_claim_id: target.claim_id.clone(), target_version: target.version,
            target_slot_id: slot.into(), kind: EvidenceKind::Derivation, source_ref: "deriv:test".into(),
            premises: p.iter().map(|(c,s)| PremiseRef { claim_id: c.claim_id.clone(), version: c.version, slot_id: (*s).into() }).collect() }
    }
    fn c1() -> ClaimVersion {
        claim("c1", Some(eq(Expr::var("dU"), Expr::add(vec![Expr::var("Q"), Expr::neg(Expr::var("W"))]))),
            &["closed_system", "thermo"], &["s1"])
    }
    fn c3() -> ClaimVersion {
        claim("c3", Some(eq(Expr::var("W"), Expr::mul(vec![Expr::var("P"), Expr::add(vec![Expr::var("V2"), Expr::neg(Expr::var("V1"))])]))),
            &["quasi_static", "constant_pressure", "thermo"], &["s1"])
    }
    fn target() -> ClaimVersion {
        claim("target", Some(eq(Expr::var("Q"), Expr::add(vec![Expr::var("dU"),
            Expr::mul(vec![Expr::var("p"), Expr::add(vec![Expr::var("v2"), Expr::neg(Expr::var("v1"))])])]))),
            &["thermo"], &["s1"])
    }

    #[test]
    fn algebra_certificate_green_and_alias_adaptation() {
        let s = symbols(); let (a,b,t) = (c1(), c3(), target());
        let cert = vec![Expr::num(-1), Expr::num(1)];
        assert_eq!(check_derivation(&[&a,&b], &t, &cert, &s).unwrap(), vec![0,1]);
    }
    #[test]
    fn algebra_certificate_red_cases_are_named() {
        let s = symbols(); let (a,b,t) = (c1(), c3(), target());
        assert_eq!(check_derivation(&[&a,&b], &t, &[Expr::num(1), Expr::num(1)], &s).unwrap_err(), "NO_DERIVATION");
        assert_eq!(check_derivation(&[&a,&a], &t, &[Expr::num(1), Expr::num(1)], &s).unwrap_err(), "REPEATED_PREMISE");
        let mut broad = t.clone(); broad.scope.push("closed_system".into());
        assert_eq!(check_derivation(&[&a,&b], &broad, &[Expr::num(-1), Expr::num(1)], &s).unwrap_err(), "SCOPE_CLASH");
        let mut bad_dim = t.clone();
        bad_dim.formal = Some(eq(Expr::var("Q"), Expr::add(vec![Expr::var("dU"), Expr::var("P")])));
        assert_eq!(check_derivation(&[&a,&b], &bad_dim, &[Expr::num(-1), Expr::num(1)], &s).unwrap_err(), "DIM_MISMATCH");
        let mut bad_alias = t.clone();
        bad_alias.formal = Some(eq(Expr::var("Q"), Expr::add(vec![Expr::var("dU"), Expr::var("Pressure")])));
        assert!(check_derivation(&[&a,&b], &bad_alias, &[Expr::num(-1), Expr::num(1)], &s).unwrap_err().starts_with("ALIAS_UNKNOWN"));
        assert_eq!(check_derivation(&[&a,&b], &a, &[Expr::num(1), Expr::num(0)], &s).unwrap_err(), "SELF_DERIVATION");
    }
    #[test]
    fn phase_counts_covered_slots_not_edges_and_withdraw_reverses_it() {
        let mut l = test_ledger();
        let c = claim("x", Some(eq(Expr::var("Q"), Expr::var("Q"))), &["test"], &["s1", "s2"]);
        l.add_claim(c.clone()).unwrap(); l.add_source(source("a")).unwrap(); l.add_source(source("b")).unwrap();
        l.add_edge(src_edge("e1", &c, "s1", "a")); l.add_edge(src_edge("e2", &c, "s1", "b"));
        l.admit("e1", "verifier"); l.admit("e2", "verifier");
        let v = l.phase("x").unwrap(); assert_eq!(v.supported_slots, vec!["s1"]); assert_eq!(v.phase, ClaimPhase::Liquid); assert_eq!(v.use_class, UseClass::AssumptionOnly);
        l.add_edge(src_edge("e3", &c, "s2", "a")); l.admit("e3", "verifier");
        assert_eq!(l.phase("x").unwrap().phase, ClaimPhase::Crystal);
        l.withdraw("e3", "test"); assert_eq!(l.phase("x").unwrap().use_class, UseClass::AssumptionOnly);
    }
    #[test]
    fn required_fields_are_rejected_not_null_or_fallback() {
        let mut l = test_ledger();
        let mut c = c1(); c.language.clear();
        assert_eq!(l.add_claim(c).unwrap_err(), "REQUIRED_FIELD_EMPTY: language");
        let mut v = serde_json::to_value(c1()).unwrap(); v.as_object_mut().unwrap().remove("claim_kind");
        assert!(serde_json::from_value::<ClaimVersion>(v).unwrap_err().to_string().contains("claim_kind"));
        let mut v = serde_json::to_value(c1()).unwrap(); v["claim_kind"] = serde_json::json!("myth");
        assert!(serde_json::from_value::<ClaimVersion>(v).is_err());
        let mut c = c1(); c.name = "   ".into();
        assert_eq!(l.add_claim(c).unwrap_err(), "REQUIRED_FIELD_EMPTY: name");
        let mut c = c1(); c.scope.clear();
        assert!(l.add_claim(c).unwrap_err().contains("scope"));
        let mut c = c1(); c.retraction_condition = None;
        assert!(l.add_claim(c).unwrap_err().contains("retraction_condition"));
        // Also a missing JSON field must fail deserialization, not become null/claim_id.
        let mut v = serde_json::to_value(c1()).unwrap();
        v.as_object_mut().unwrap().remove("name");
        let e = serde_json::from_value::<ClaimVersion>(v).unwrap_err().to_string();
        assert!(e.contains("name"), "unexpected serde error: {e}");
        // A missing name never produces a ledger claim by fallback.
        assert!(l.phase("c1").is_err());
    }
    #[test]
    fn authorship_requires_real_signatures_and_registered_identity() {
        let c = c1();
        assert!(c.validate_authorship_self_contained().is_ok());
        assert!(SignerDirectory::default().verify_claim(&c).is_err()); // self-valid alone is not trusted
        assert!(test_directory().verify_claim(&c).is_ok());
        let mut unsigned = c.clone(); unsigned.authors.clear();
        assert_eq!(unsigned.validate_required().unwrap_err(), "REQUIRED_FIELD_EMPTY: authors");
        let mut tampered = c.clone(); tampered.name = "not c1".into();
        assert!(matches!(tampered.validate_required().unwrap_err().as_str(), "ORIGINAL_CID_MISMATCH" | "SIGNATURE_INVALID: Jason"));
        let mut no_origin = c.clone(); no_origin.authors.remove(0);
        assert_eq!(sign_claim(no_origin).validate_required().unwrap_err(), "MISSING_ORIGINATOR");
        let mut all_registrar = c.clone(); for a in &mut all_registrar.authors { a.contributor_role = Some(ContributorRole::Registrar); }
        assert_eq!(sign_claim(all_registrar).validate_required().unwrap_err(), "MISSING_ORIGINATOR");
        let mut human_l0 = c.clone(); human_l0.authors[0].l0_hash = Some("l0:pretend".into());
        assert_eq!(sign_claim(human_l0).validate_required().unwrap_err(), "HUMAN_MUST_NOT_HAVE_L0_HASH");
        let mut helix_no_hash = c.clone(); helix_no_hash.authors[1].l0_hash = None;
        assert_eq!(sign_claim(helix_no_hash).validate_required().unwrap_err(), "HELIX_L0_HASH_REQUIRED");
        let mut wrong_directory = SignerDirectory::default();
        wrong_directory.register_human("Jason", human_key().verifying_key()).unwrap();
        wrong_directory.register_helix("l0:test-dash", human_key().verifying_key()).unwrap();
        assert!(wrong_directory.verify_claim(&c).unwrap_err().starts_with("SIGNER_KEY_MISMATCH"));
        let mut untrusted = ClaimLedger::with_directory(SignerDirectory::default());
        assert!(untrusted.add_claim(c).is_err());
    }
    #[test]
    fn new_version_cannot_drop_previously_signed_authors() {
        let mut d = test_directory();
        d.register_helix("l0:other", helix_key().verifying_key()).unwrap();
        let mut l = ClaimLedger::with_directory(d);
        let mut old = c1();
        old.authors.push(author_stamp("Another Contributor", ContributorType::Helix, ContributorRole::Contributor, Some("l0:other"), &helix_key()));
        let old = sign_claim(old); l.add_claim(old.clone()).unwrap();
        let mut v2 = old.clone(); v2.version = 2; v2.supersedes = Some(1);
        v2.name = "c1 corrected".into(); v2.gloss = "c1 corrected".into();
        let mut dropped = v2.clone(); dropped.authors.remove(2);
        assert_eq!(l.add_claim(sign_claim(dropped)).unwrap_err(), "SUPERSEDED_AUTHOR_REMOVED: Another Contributor");
        l.add_claim(sign_claim(v2)).unwrap();
        assert_eq!(l.latest_claim("c1").unwrap().version, 2);
    }
    #[test]
    fn ledger_verify_derivation_requires_crystal_premises_and_green_certificate() {
        let mut l = test_ledger();
        for d in symbols().defs.values() { l.add_symbol(d.clone()); }
        let (a, b, t) = (c1(), c3(), target());
        for c in [&a, &b, &t] { l.add_claim(c.clone()).unwrap(); }
        for (c, sid) in [(&a, "sa"), (&b, "sb")] {
            l.add_source(source(sid)).unwrap();
            let eid = format!("e-{}", c.claim_id);
            l.add_edge(src_edge(&eid, c, "s1", sid)); l.admit(&eid, "verifier");
        }
        let prem = vec![
            PremiseRef { claim_id: "c1".into(), version: 1, slot_id: "s1".into() },
            PremiseRef { claim_id: "c3".into(), version: 1, slot_id: "s1".into() },
        ];
        let cert = vec![Expr::num(-1), Expr::num(1)];
        assert_eq!(l.verify_derivation(&prem, "target", "s1", &cert).unwrap(), vec![0, 1]);
        let mut not_ready = test_ledger();
        for d in symbols().defs.values() { not_ready.add_symbol(d.clone()); }
        not_ready.add_claim(a.clone()).unwrap(); not_ready.add_claim(t.clone()).unwrap();
        assert_eq!(not_ready.verify_derivation(&prem, "target", "s1", &cert).unwrap_err(), "PREMISE_NOT_CRYSTAL: c1");
        assert_eq!(l.verify_derivation(&prem, "target", "nope", &cert).unwrap_err(), "TARGET_SLOT_NOT_FOUND");
    }

    #[test]
    fn signed_admission_binds_edge_and_verifier_pubkey() {
        let vk = SigningKey::from_bytes(&[77u8; 32]);
        let mut d = test_directory(); d.register_human("Independent Verifier", vk.verifying_key()).unwrap();
        let mut l = ClaimLedger::with_directory(d);
        for def in symbols().defs.values() { l.add_symbol(def.clone()); }
        let (a, b, t) = (c1(), c3(), target());
        for c in [&a,&b,&t] { l.add_claim(c.clone()).unwrap(); }
        for (c, sid) in [(&a,"sa"),(&b,"sb")] {
            l.add_source(source(sid)).unwrap(); let eid = format!("e-{}", c.claim_id);
            l.add_edge(src_edge(&eid, c, "s1", sid)); l.admit(&eid, "verifier");
        }
        let prem = vec![PremiseRef{claim_id:"c1".into(),version:1,slot_id:"s1".into()}, PremiseRef{claim_id:"c3".into(),version:1,slot_id:"s1".into()}];
        assert_eq!(l.verify_derivation(&prem, "target", "s1", &[Expr::num(-1), Expr::num(1)]).unwrap(), vec![0,1]);
        let edge = EdgeCandidate { edge_id: "dv".into(), target_claim_id: "target".into(), target_version: 1, target_slot_id: "s1".into(),
            kind: EvidenceKind::Derivation, source_ref: "candidate:dv".into(), premises: prem };
        let cid = edge_candidate_cid(&edge).unwrap();
        let mut verifier = HonorStamp { contributor_name: "Independent Verifier".into(), contributor_type: ContributorType::Human,
            l0_hash: None, contributor_role: Some(ContributorRole::Verifier),
            public_key: Some(hex::encode(vk.verifying_key().to_bytes())), evidence_type: EvidenceType::HumanCitation,
            citation: None, timestamp: test_time(), original_cid: cid, signature: String::new() };
        assert_eq!(l.admit_signed("dv", verifier.clone()).unwrap_err(), "EDGE_NOT_FOUND");
        l.add_edge(edge.clone());
        verifier.signature = hex::encode(vk.sign(&admission_signing_message(&edge, &verifier).unwrap()).to_bytes());
        assert_eq!(l.phase("target").unwrap().phase, ClaimPhase::Liquid);
        let mut forged = verifier.clone(); forged.signature = hex::encode([0u8; 64]);
        assert_eq!(l.admit_signed("dv", forged).unwrap_err(), "ADMISSION_SIGNATURE_INVALID");
        let mut wverifier = verifier.clone();
        l.admit_signed("dv", verifier).unwrap();
        assert_eq!(l.phase("target").unwrap().phase, ClaimPhase::Crystal);
        let wmsg = withdrawal_signing_message(&edge, "source retracted", &wverifier).unwrap();
        wverifier.signature = hex::encode(vk.sign(&wmsg).to_bytes());
        let mut wforged = wverifier.clone(); wforged.signature = hex::encode([1u8; 64]);
        assert_eq!(l.withdraw_signed("dv", "source retracted", wforged).unwrap_err(), "WITHDRAWAL_SIGNATURE_INVALID");
        l.withdraw_signed("dv", "source retracted", wverifier).unwrap();
        assert_eq!(l.phase("target").unwrap().phase, ClaimPhase::Liquid);
    }

    #[test]
    fn search_cards_default_only_citable_and_finds_name_alias_formula() {
        let mut l = test_ledger();
        let mut c = c1(); c.name = "热力学第一定律".into(); c.aliases = vec!["闭系能量守恒".into(), "第一定律".into()];
        let c = sign_claim(c); l.add_claim(c.clone()).unwrap();
        l.add_source(source("s")).unwrap(); l.add_edge(src_edge("e", &c, "s1", "s")); l.admit("e", "verifier");
        let by_name = l.search_cards("热力学", false, 10).unwrap();
        assert_eq!(by_name.len(), 1); assert_eq!(by_name[0].name, "热力学第一定律");
        assert_eq!(by_name[0].use_class, UseClass::Citable);
        assert_eq!(l.search_cards("闭系能量守恒", false, 10).unwrap().len(), 1);
        assert_eq!(l.search_cards("dU", false, 10).unwrap().len(), 1); // formula token
        assert_eq!(l.search_cards("热力学第一定律 和 闭系能量守恒 怎么推？", false, 10).unwrap().len(), 1); // long sentence containing name/alias
        assert!(l.search_cards("no-such-claim", false, 10).unwrap().is_empty());
        let mut l2 = test_ledger(); let pending = c1(); l2.add_claim(pending).unwrap();
        assert!(l2.search_cards("c1", false, 10).unwrap().is_empty());
        assert_eq!(l2.search_cards("c1", true, 10).unwrap().len(), 1);
    }
    #[test]
    fn unformalized_is_not_citable() {
        let mut l = test_ledger();
        let c = claim("x", None, &["test"], &["s1"]); l.add_claim(c.clone()).unwrap(); l.add_source(source("a")).unwrap();
        l.add_edge(src_edge("e1", &c, "s1", "a")); l.admit("e1", "verifier");
        let v = l.phase("x").unwrap(); assert!(v.unformalized); assert_eq!(v.phase, ClaimPhase::Liquid); assert_eq!(v.use_class, UseClass::Candidate);
    }
    #[test]
    fn source_base_case_and_derivation_edge_need_current_crystal_premises() {
        let mut l = test_ledger(); let (a,b,t) = (c1(), c3(), target());
        for (c,sid) in [(&a,"src-c1"),(&b,"src-c3")] {
            l.add_claim(c.clone()).unwrap(); l.add_source(source(sid)).unwrap(); l.add_edge(src_edge(&format!("e-{}",c.claim_id), c, "s1", sid)); l.admit(&format!("e-{}",c.claim_id), "verifier");
        }
        assert_eq!(l.phase("c1").unwrap().phase, ClaimPhase::Crystal);
        l.add_claim(t.clone()).unwrap(); l.add_edge(deriv_edge("dt", &t, "s1", &[(&a,"s1"),(&b,"s1")])); l.admit("dt", "verifier");
        assert_eq!(l.phase("target").unwrap().phase, ClaimPhase::Crystal);
        // withdrawing a premise's support drops the derivation edge
        l.withdraw("e-c1", "test");
        assert_eq!(l.phase("c1").unwrap().phase, ClaimPhase::Liquid);
        assert_eq!(l.phase("target").unwrap().phase, ClaimPhase::Liquid);
    }
    #[test]
    fn signer_directory_sidecar_roundtrip() {
        let d = test_directory();
        let json = d.to_json().unwrap();
        let d2 = SignerDirectory::from_json(&json).unwrap();
        assert!(d2.verify_claim(&c1()).is_ok());
        let _ = d2;
    }

}
