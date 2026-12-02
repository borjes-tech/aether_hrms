---
name: gortex-hr-onboarding-src-employee
description: "Work in the hr_onboarding/src · employee area — 173 symbols across 6 files (79% cohesion)"
---

# hr_onboarding/src · employee

173 symbols | 6 files | 79% cohesion

## When to Use

Use this skill when working on files in:
- `hr_onboarding/src/common.rs`
- `hr_onboarding/src/departure.rs`
- `hr_onboarding/src/exit.rs`
- `hr_onboarding/src/rules.rs`
- `hr_onboarding/src/run.rs`
- `hr_onboarding/src/setup.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr_onboarding/src/common.rs` | employee, caller_user, my_employee, today_date, is_officer, ... |
| `hr_onboarding/src/departure.rs` | set_item, description, notice_fields, input, new_line, ... |
| `hr_onboarding/src/exit.rs` | interviewer, departure_live, departure, id, input, ... |
| `hr_onboarding/src/rules.rs` | parse, gate_open, a_departure_goes_from_notice_to_clearance_on_its_last_day, last_day, tasks, ... |
| `hr_onboarding/src/run.rs` | reopen, received, anchors, employee, start, ... |
| `hr_onboarding/src/setup.rs` | new_reason, input, pick_template, job, department, ... |

## Entry Points

- `hr_onboarding/src/rules.rs::a_chain_stops_at_a_loop_and_at_the_bound`

## Connected Communities

- **hr/src +23 dirs** (5 cross-edges)
- **hr/src +15 dirs** (5 cross-edges)
- **hr_onboarding/src · day** (4 cross-edges)
- **hr_onboarding/src · plan_task** (4 cross-edges)
- **hr_onboarding/src · place_hold** (2 cross-edges)
- **hr_recruitment/src +16 dirs** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-83")
explore(operation:"context", task:"understand hr_onboarding/src · employee", format:"gcx")
relations(operation:"usages", target:{symbol:"hr_onboarding/src/rules.rs::a_chain_stops_at_a_loop_and_at_the_bound"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
