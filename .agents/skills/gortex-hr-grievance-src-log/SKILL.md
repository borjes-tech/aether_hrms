---
name: gortex-hr-grievance-src-log
description: "Work in the hr_grievance/src · log area — 118 symbols across 3 files (86% cohesion)"
---

# hr_grievance/src · log

118 symbols | 3 files | 86% cohesion

## When to Use

Use this skill when working on files in:
- `hr_grievance/src/cases.rs`
- `hr_grievance/src/common.rs`
- `hr_grievance/src/rules.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr_grievance/src/cases.rs` | accused, person, list, input, findings, ... |
| `hr_grievance/src/common.rs` | today_date, is_admin, id, employee, my_employee, ... |
| `hr_grievance/src/rules.rs` | Assign, Appeal, text, Investigating, Appealed, ... |

## Connected Communities

- **hr/src +23 dirs** (5 cross-edges)
- **hr_grievance/src · sla_and_escalation** (4 cross-edges)
- **hr_grievance/src · present** (3 cross-edges)
- **hr_grievance/src · an_investigator_is_not_a_party_…** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-59")
explore(operation:"context", task:"understand hr_grievance/src · log", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
