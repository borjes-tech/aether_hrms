---
name: gortex-hr-loan-src-apply
description: "Work in the hr_loan/src · apply area — 87 symbols across 3 files (79% cohesion)"
---

# hr_loan/src · apply

87 symbols | 3 files | 79% cohesion

## When to Use

Use this skill when working on files in:
- `hr_loan/src/common.rs`
- `hr_loan/src/loans.rs`
- `hr_loan/src/rules.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr_loan/src/common.rs` | code, field, require_admin, record, currency_places, ... |
| `hr_loan/src/loans.rs` | Disburse, quote, loan_id, benefit, reverse, ... |
| `hr_loan/src/rules.rs` | foreclosure, on, unpaid |

## Connected Communities

- **hr/src +15 dirs** (9 cross-edges)
- **hr/src +23 dirs** (6 cross-edges)
- **hr_loan/src · n** (5 cross-edges)
- **hr_loan/src · me_id** (2 cross-edges)
- **hr_loan/src · parse** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-76")
explore(operation:"context", task:"understand hr_loan/src · apply", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
