# Memory → observation proposal bridge v0 (P2)

Status: implemented pending-proposal path; **not** automatic claim admission.

## What exists

- `ObservationProposal` (core): `proposal_id`, `memory_node_id`, `source_session`, `speaker`,
  `observed_at`, `excerpt` (from the real node), `name/gloss/formal/scope/assumptions`,
  `claim_kind=observation`, `status=pending`, `created_at`, `proposer`.
- RPC `L2ProposeObservation`: server reads the existing L1/L3 memory node by UUID, copies its text,
  parses `Session: run-...` / `craft#run-...` provenance and speaker (`user` / `helix-craft`), parses
  optional formal JSON, stores a pending proposal in SQLite table `claim_proposals` (INSERT OR IGNORE).
- RPC `L2ListObservationProposals`: read pending proposals.

## Hard boundary

A proposal is **not** a `ClaimVersion`, has no authors/signatures, is never added to `claim_events`,
never appears in L2ClaimList, cannot be Citable, and cannot be a derivation premise.  No automatic
memory → claim promotion.  Promotion must supply a signed ClaimVersion + explicit source/slot and
pass verifier admission; the v0 operator path is a separate later workflow (not silently done here).

Tests (`l2_claim_api`): real node → pending proposal with correct source_session/speaker/excerpt;
proposal list; ClaimLedger still empty; L2List(query) cannot find it.

## Controlled snowball (formal claims)

`verify_derivation` green is candidate-only. Signed `L2AdmitDerivation` (verifier HonorStamp, Ed25519)
makes an admitted target Crystal/Citable.  New regression proves reuse: after admitting target,
`target + c1 → derived_w` returns green with `used_premise_indices=[0,1]`, and `admitted=false`.
A one-premise reuse is correctly rejected with `SINGLE_SOURCE_NOT_DERIVATION`.

## Known boundary

`algebra-v0` has no observation/natural-language grammar, so a memory observation can stay a
pending proposal but cannot become a Citable premise without an explicit formalization; this is a
deliberate gate, not silent promotion.  A future promotion workflow still needs human signatures.

## Verified operator chain (test-level, no automatic promotion)

`l2_claim_api::signed_observation_admission_produces_a_reusable_premise_after_real_proposal` passes:

1. real L3 memory → `L2ProposeObservation` → pending `ObservationProposal`;
2. signed ClaimVersion (claim_id = proposal_id) is checked by `ClaimLedger::add_claim`;
3. before admission, using it as a premise is rejected `PREMISE_NOT_CRYSTAL`;
4. add a memory source record + source edge naming the **real memory node**, then verifier-signed
   admission (`admit_signed`) makes it Citable/Crystal;
5. `verify_derivation` using this observation claim + c3 → target returns green, used [0,1], admitted=false.

This path is still operator/test-level (there is no promote RPC/UI, and no automatic promotion); it
demonstrates the intended gate, not a background "memory becomes knowledge" loop.
