---
name: gortex-hr-assets-src-1-dirs
description: "Work in the hr_assets/src +1 dirs area — 115 symbols across 4 files (84% cohesion)"
---

# hr_assets/src +1 dirs

115 symbols | 4 files | 84% cohesion

## When to Use

Use this skill when working on files in:
- `hr_assets/src/assets.rs`
- `hr_assets/src/common.rs`
- `hr_assets/src/rules.rs`
- `hr_recruitment/src/application.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr_assets/src/assets.rs` | asset, assign_checked, category, asset, odometer, ... |
| `hr_assets/src/common.rs` | is_admin, require_admin, my_employee, today_date |
| `hr_assets/src/rules.rs` | distance, Return, Retired, Assign, name, ... |
| `hr_recruitment/src/application.rs` | input |

## Entry Points

- `hr_assets/src/rules.rs::custody_follows_the_moves_and_nothing_else`

## Connected Communities

- **hr/src +15 dirs** (5 cross-edges)
- **hr/src +23 dirs** (2 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-22")
explore(operation:"context", task:"understand hr_assets/src +1 dirs", format:"gcx")
relations(operation:"usages", target:{symbol:"hr_assets/src/rules.rs::custody_follows_the_moves_and_nothing_else"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
