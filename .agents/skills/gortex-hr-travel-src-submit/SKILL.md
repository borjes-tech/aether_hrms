---
name: gortex-hr-travel-src-submit
description: "Work in the hr_travel/src · submit area — 117 symbols across 3 files (84% cohesion)"
---

# hr_travel/src · submit

117 symbols | 3 files | 84% cohesion

## When to Use

Use this skill when working on files in:
- `hr_travel/src/common.rs`
- `hr_travel/src/rules.rs`
- `hr_travel/src/trip.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr_travel/src/common.rs` | require_admin, decimal_of, code, today_date, currency_places, ... |
| `hr_travel/src/rules.rs` | settle_by, grace_days, end |
| `hr_travel/src/trip.rs` | record, purpose, input, lodging_reason, trip, ... |

## Connected Communities

- **hr/src +23 dirs** (7 cross-edges)
- **hr_travel/src · d** (6 cross-edges)
- **hr_travel/src · n** (4 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-132")
explore(operation:"context", task:"understand hr_travel/src · submit", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
