---
name: gortex-hr-performance-src-1-dirs
description: "Work in the hr_performance/src +1 dirs area — 202 symbols across 7 files (81% cohesion)"
---

# hr_performance/src +1 dirs

202 symbols | 7 files | 81% cohesion

## When to Use

Use this skill when working on files in:
- `hr_attendance/src/rules.rs`
- `hr_performance/src/common.rs`
- `hr_performance/src/cycle.rs`
- `hr_performance/src/extras.rs`
- `hr_performance/src/goals.rs`
- `hr_performance/src/rules.rs`
- `hr_performance/src/skills.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr_attendance/src/rules.rs` | PartialOrd, Ord |
| `hr_performance/src/common.rs` | value, int, require_admin, record, field, ... |
| `hr_performance/src/cycle.rs` | weights_of, appraisal, kras, my_review_ids, w_goal, ... |
| `hr_performance/src/extras.rs` | employee, employee_id, input, name, input, ... |
| `hr_performance/src/goals.rs` | input, target, name, New, employee_id, ... |
| `hr_performance/src/rules.rs` | skill_gap, reminder_due, max, items, ManagerReview, ... |
| `hr_performance/src/skills.rs` | rate, current_levels, reason, Rate, job, ... |

## Connected Communities

- **hr/src +15 dirs** (17 cross-edges)
- **hr/src +23 dirs** (17 cross-edges)
- **hr_performance/src** (12 cross-edges)
- **hr_recruitment/src +16 dirs** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-107")
explore(operation:"context", task:"understand hr_performance/src +1 dirs", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
