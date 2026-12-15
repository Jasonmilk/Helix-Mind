//! **进程内计数器**（2026-12-15 · 为 A4/A7「0-LLM」提供可红读数）。
//!
//! 为什么需要：A4/A7 说的是"这条路径不调 LLM"，但"没调"必须能被**测出来**，
//! 否则只是一句声明。本模块只做一件事：给 LLM 调用一个可读的计数（单一源）。
use std::sync::atomic::{AtomicU64, Ordering};

static LLM_CALLS: AtomicU64 = AtomicU64::new(0);

/// 进程启动以来对 LLM 网关发起的调用数。
pub fn llm_calls() -> u64 { LLM_CALLS.load(Ordering::SeqCst) }

/// 记一次 LLM 调用（只在真正发出网关请求处调用）。
pub fn bump_llm_calls() { LLM_CALLS.fetch_add(1, Ordering::SeqCst); }

static STORAGE_WRITES: AtomicU64 = AtomicU64::new(0);

/// 进程启动以来经 `StorageEngine` 写入（WAL/SQLite 投影）的次数。
pub fn storage_writes() -> u64 { STORAGE_WRITES.load(Ordering::SeqCst) }

/// 记一次存储写入（每个写入口调一次）。
pub fn bump_storage_writes() { STORAGE_WRITES.fetch_add(1, Ordering::SeqCst); }
