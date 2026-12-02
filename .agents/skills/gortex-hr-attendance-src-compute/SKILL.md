---
name: gortex-hr-attendance-src-compute
description: "Work in the hr_attendance/src · compute area — 170 symbols across 6 files (87% cohesion)"
---

# hr_attendance/src · compute

170 symbols | 6 files | 87% cohesion

## When to Use

Use this skill when working on files in:
- `hr_attendance/src/common.rs`
- `hr_attendance/src/day.rs`
- `hr_attendance/src/overtime.rs`
- `hr_attendance/src/punch.rs`
- `hr_attendance/src/rules.rs`
- `hr_attendance/src/setup.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr_attendance/src/common.rs` | person, employed_on, day, person, day_kind, ... |
| `hr_attendance/src/day.rs` | date, date, stored, person, by, ... |
| `hr_attendance/src/overtime.rs` | kind, kind_of, name, kind_name |
| `hr_attendance/src/punch.rs` | import, input, at, value, degrees, ... |
| `hr_attendance/src/rules.rs` | direction, scheduled, late_window, kind, Review, ... |
| `hr_attendance/src/setup.rs` | assignment_on, day, record, employee_id, shift_of |

## Entry Points

- `hr_attendance/src/rules.rs::an_overnight_shift_belongs_to_the_day_it_starts_and_catches_the_morning_out`

## Connected Communities

- **hr/src +23 dirs** (10 cross-edges)
- **hr/src +15 dirs** (3 cross-edges)
- **hr_career/src +4 dirs** (2 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-28")
explore(operation:"context", task:"understand hr_attendance/src · compute", format:"gcx")
relations(operation:"usages", target:{symbol:"hr_attendance/src/rules.rs::an_overnight_shift_belongs_to_the_day_it_starts_and_catches_the_morning_out"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
