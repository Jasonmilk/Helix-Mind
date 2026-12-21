# L2 Formal Grammar v0 — 纯代数等式（Accepted）

> 状态：**Accepted — Accountable 于 2026-12-21 同意「一并推进」并授权实现**。
> Implementation (v0 pure core): `crates/helix-mind-core/src/l2_claim.rs`；未接 SQLite / API。
> 依据：`ADR-0046` Accepted + `l2-claim-shape-v0` Accepted。
> 范围：**只收带量纲的标量代数等式**。不等式、微分、极限、三角函数、分段条件等
> 一律 `unsupported`，不得“看起来像”就判绿。

## 1. 表示原则

- **AST 是 formal 主载荷；人读公式/LaTeX 是视图**。两者不一致时以 AST 为准，视图是派生。
- AST 由 JSON 表示；不接受解析器从自然语言“猜”公式。
- canonical 形式必须确定性：同语义、同改写顺序 ⇒ 同序列化（具体规范由实现期测试钉）。
- 数字为精确有理数；浮点近似不进入 v0 证明层。
- 量纲走受控向量：`(M, L, T, Theta, N, I)`，各分量为整数。
- 变量先做**登记别名**的机械展开；未登记名称 ⇒ `ALIAS_UNKNOWN`，绝不做最近似匹配。

## 2. AST

```text
Expr =
  { "kind": "num", "value": "1" }              // 精确有理：整数或 "3/2"（无浮点）
| { "kind": "var", "name": "P" }               // 变量/常量符号，查 SymbolDef
| { "kind": "add", "args": [Expr, ...] }       // 2+ 项
| { "kind": "mul", "args": [Expr, ...] }       // 2+ 项
| { "kind": "pow", "base": Expr, "exp": <整数> }
| { "kind": "neg", "arg": Expr }
```

- `add`/`mul` 为 n 元；可结合、可交换。
- `pow` 只接受整数指数。
- v0 不支持：函数调用、微分/积分、比较、布尔、绝对值、三角函数、条件表达式。

Statement（v0 仅这一种）：

```json
{ "kind": "eq", "lhs": <Expr>, "rhs": <Expr> }
```

Claim 的 `formal` 记录：

```json
{
  "grammar_id": "algebra-v0",
  "expression": { "kind": "eq", "lhs": ..., "rhs": ... }
}
```

## 3. SymbolDef / 量纲

```json
{
  "symbol": "P",
  "aliases": ["p"],
  "meaning": "压强",
  "dimension": [1, -1, -2, 0, 0, 0],
  "unit": "Pa"
}
```

- `symbol` 在全库唯一；`aliases` 全局唯一，不得和别的 symbol/alias 撞。
- SymbolDef 属于带版本的符号/量纲表；claim 引用该版本。
- 变量名大小写敏感；别名展开在执行时做一次，展开后仍未知的符号 ⇒ `SYMBOL_UNKNOWN`。
- 数字字面量无量纲。`0` 不能当“未知”；`null` 才是不知道。
- 量纲判定：num → 0 向量；add 的各子项必须同向量；mul 向量相加；pow 向量乘以整数；
  var 查 SymbolDef。不同则 `DIM_MISMATCH`。
- 未登记单位/常数（如 R）不是魔法值：它们必须在 SymbolDef 中声明，参数来源可查。

## 4. v0 推导判定

输入：

```text
premises: [(claim_id, version, slot_id), ...]
target:   (claim_id, version, slot_id)
```

前置校验（任何一项失败都 RED，并给具名 reason）：

- grammar_id = `algebra-v0`；AST 合法且变量/别名可解析；
- 每个 premise 当前有效且为 Crystal（或按调用方明确允许的 conditional 模式，另见 §6）；
- target scope ⊆ **每个** premise 的 scope；
- 量纲：premise 等式两边同量纲；target 两边同量纲；
- 无重复前提实体；无循环依赖。

判定规则 `algebra.ideal_membership.v0`：

```text
p_i = lhs_i - rhs_i                    // 每条 premise 的多项式
f   = target.lhs - target.rhs
f ∈ ideal(p_1, ..., p_n) over Q[Σ] ⇒ GREEN
否则 ⇒ NO_DERIVATION
```

- 必须带可展开的证明证书（至少：使用了哪些前提、归约过程/乘子）；证书不可展开 ⇒ RED。
- v0 实现校验**调用方给出的证书** `Σ q_i·p_i = f`（精确有理数多项式）；不内置 Groebner 搜索。找 q_i 是上层工具的事，判绿只信任证书验证。
- 自证一律拒绝：target 与某条 premise 本质相同、重复判绿 ⇒ `SELF_DERIVATION`。
- 推导至少需要 **两个不同的有效 premise 实体**；单源重复不得算推导。
- 绿只表示“形式蕴含 + 量纲/scope 通过”，不表示前提在现实中为真。
- 只计算候选 derivation edge，`admitted=false`；相态仍须独立准入 + ledger 折叠。
- 实现入口：`check_derivation`（证书→used indices）；`ClaimLedger::phase`（只读折叠）。
- 当前 v0 测试：`cargo test -p helix-mind-core l2_claim`（5 passed）。

## 5. 具名结果码

```text
GREEN
ALIAS_UNKNOWN / SYMBOL_UNKNOWN / UNKNOWN_GRAMMAR
DIM_MISMATCH / UNSUPPORTED_OPERATOR / NON_POLYNOMIAL_SCOPE
SCOPE_CLASH / SOURCE_NOT_CRYSTAL / SOURCE_NOT_FORMALIZED
REPEATED_PREMISE / SELF_DERIVATION / SINGLE_SOURCE_NOT_DERIVATION
NO_DERIVATION / NO_CERTIFICATE
```

## 6. 关于胶体前提

v0 只允许 **Crystal 前提**进入自动 GREEN 推导。
如果要用带 assumptions 的胶体前提，必须走独立的 conditional 推导模式：
结论继承所有 assumptions / retraction_condition，并仍不能被当作 Crystal 引用。
v0 不实现这个模式；未支持前不得默认把胶体前提算进 GREEN。

## 7. 真实样例（形状，不是仓内验收）

```text
C1  gloss: 闭系热力学第一定律
    formal: dU = Q - W
    scope: [closed_system, thermo]
C3  gloss: 准静态定压功
    formal: W = P*(V2 - V1)
    scope: [quasi_static, constant_pressure, thermo]
目标  gloss: 定压热 Q = ΔU + PΔV
    formal: Q = dU + P*(V2 - V1)
    scope: [thermo]
```

- alias `p→P`, `v1→V1`, `v2→V2` 必须已在 SymbolDef 登记。
- 目标 scope `thermo` 必须被 C1、C3 两个来源都覆盖（C1 有 closed_system/thermo，C3 有 quasi_static/constant_pressure/thermo）。
- 量纲均归一到能量 `M L² T⁻²`。
- 若量纲错、scope 不相容、别名未知、无证书、源非晶体、重复源、自证 ⇒ 具名 RED。

## 8. 不在 v0

- 不等式、微分、微分方程、极限、数值近似；
- 概率/统计推理、因果论证、自然语言“因为”的语义；
- 单位换算/常数数值的完整处理；
- 自动把自然语言改写为 formal（翻译属于提案，须独立准入）；
- 把 GREEN 直接写进相态。

## 9. 下一步（本 DRAFT 通过后）

1. 写 3–5 条样例 claim 的机器可读 fixture；
2. 实现纯函数：alias 展开 / 量纲 / scope / slot coverage / ledger fold；
3. 对上述失败码写反例测试；
4. 最后才写 `algebra.ideal_membership.v0` 的推导内核。

## 10. 语义边界（2026-12-22 实测）

`verify_derivation` 的 green 只是 `algebra-v0` 里的多项式恒等式成立，且 `admitted=false` 仍是候选；
它不证明口径/假设正确，也不证明因果机制或“理解为什么”。`claim_kind=model` 或 `observation`
只标明主张类别，当前没有机制/因果推理的语法或验证器。因此：

- 不能把 green 写成“已验证事实”或“理解”；
- 需要解释“为什么”时，必须另立机制/model claim，写清假设、scope 与证据，不能拿代数恒等式冒充；
- natural-language → formal 的翻译是 proposal（须独立审核/签名），不是自动事实化。
