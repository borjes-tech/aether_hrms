---
name: gortex-hr-career-src-4-dirs
description: "Work in the hr_career/src +4 dirs area — 102 symbols across 9 files (76% cohesion)"
---

# hr_career/src +4 dirs

102 symbols | 9 files | 76% cohesion

## When to Use

Use this skill when working on files in:
- `hr_attendance/src/setup.rs`
- `hr_career/src/change.rs`
- `hr_career/src/common.rs`
- `hr_career/src/grade.rs`
- `hr_career/src/letter.rs`
- `hr_career/src/rules.rs`
- `hr_fleet/src/lib.rs`
- `hr_leave/src/extra.rs`
- `hr_payroll/src/run.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr_attendance/src/setup.rs` | len, rotation, step_index, day, day, ... |
| `hr_career/src/change.rs` | ask, input, approve, band_exception, differing, ... |
| `hr_career/src/common.rs` | today_date, actor, decimal_of, my_employee, is_admin, ... |
| `hr_career/src/grade.rs` | by_code, code |
| `hr_career/src/letter.rs` | last_day, body, input, template, input, ... |
| `hr_career/src/rules.rs` | within_band, parse, max, text, render, ... |
| `hr_fleet/src/lib.rs` | days, services_due |
| `hr_leave/src/extra.rs` | to, only_days_off_count_toward_a_claim, from, calendar, days_off |
| `hr_payroll/src/run.rs` | run, dates |

## Entry Points

- `hr_attendance/src/setup.rs::a_rotation_repeats_from_its_anchor_both_ways`

## Connected Communities

- **hr/src +15 dirs** (8 cross-edges)
- **hr/src +23 dirs** (6 cross-edges)
- **hr_career/src · check_kind** (1 cross-edges)
- **hr_career/src · new_code** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-36")
explore(operation:"context", task:"understand hr_career/src +4 dirs", format:"gcx")
relations(operation:"usages", target:{symbol:"hr_attendance/src/setup.rs::a_rotation_repeats_from_its_anchor_both_ways"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
