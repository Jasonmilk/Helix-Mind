# Context lanes v0 — Instruction / Claim / Episode

Status: implemented proof-track projection (2026-12-22). Read-only contract; no new truth store.

## 三个泳道（不是三个“层级”）

| lane | 来源 | 是事实吗 | 进入条件 | 能力 |
|---|---|---|---|---|
| Instruction | 系统提示 / gene lock（后续可含 CLAUDE.md 类） | 否，是规则 | 每轮 system prompt | 约束行为；不能当知识引用 |
| Claim | L2 `ClaimLedger` | 是，带证据的受控主张 | Citable 且实际 fit `l2_inject_chars`；formal/version/slots/source/signature 通过 | `verify_derivation`、可被准入 |
| Episode | L1/L3 memory nodes | 否，是“某次发生/说过”的观察 | memory query + Mind assembly budget（`dropped_ids` 决定有没有进 prompt） | 回忆/经历；不是 premise |

L2 与 L3 不合并：记忆 → 知识必须显式 proposal → formalize → source/signature → admit；
不能因为“模型记得”就自动 Citable。`verify_derivation` green 仍只是 candidate（admitted=false）。

## context_manifest-v0（在 `context/inject.choice.context_manifest`）

```json
{
  "schema": "context-manifest-v0",
  "instructions": {"lane": "instruction", "included": true, "chars": 4802},
  "claims": {"lane": "claim", "retrieved": 3, "items": [
    {"kind": "claim", "claim_id": "c1", "name": "...", "use_class": "citable", "content_cid": "sha256:...", "included": true}
  ]},
  "episodes": {"lane": "episode", "retrieved": 21, "items": [
    {"kind": "episode", "node_id": "...", "tier": "L3", "when": "...",
     "source_session": "run-...-p...", "speaker": "user",
     "included": true, "dropped_reason": null,
     "tail_metadata_stripped": false, "chars": 239}
  ]}
}
```

- `claims.items` = actual injected claim briefs (same selection as `fold_l2_claims_with_used`). A retrieved
  but over-budget claim is omitted and `claims.retrieved` still shows total.
- `episodes.items.included` = memory would be injected (memory budget > 0, assembled tail nonempty) AND
  its id is not in Mind's `dropped[]`. Never inferred from count.
- `dropped_reason`: `"budget"` or `"not_assembled"` (budget off / no assembly), else null.
- `source_session` is computed from the node's `Session:` string or `craft#run-...` provenance. `speaker` currently
  only `user` / `helix-craft` / null (unknown); it is not invented. `tail_metadata_stripped` means a node was kept
  but its experience-tail metadata was stripped by assembly.
- Old/v0 nodes have no structured speaker/seq; missing values show as `来源未标注` not as a guessed source.
  A session id absent from the current index is labelled **旧经历已归档**, not `来源未知`.

## UI

Cellrix proof track reads this manifest and shows a top-level “上下文三泳道” panel: counts, injected claim
ids/names, included episode provenance (`node_id / tier / when / speaker / source_session`), and raw JSON.
The raw event stream remains the source of truth; this is a projection.

## Boundaries / known gaps

- v0 does not persist a separate instruction inventory; it records identity chars present in the prompt.
- v0 still has no field for turn/seq or a quote span; source_session + node_id + content excerpt is the
  join key. A later v1 should add `(session_id, period_id, seq)`.
- No automatic memory→claim promotion. P2 defines the proposal path.
