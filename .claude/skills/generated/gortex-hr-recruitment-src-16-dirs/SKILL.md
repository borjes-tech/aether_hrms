---
name: gortex-hr-recruitment-src-16-dirs
description: "Work in the hr_recruitment/src +16 dirs area — 160 symbols across 21 files (67% cohesion)"
---

# hr_recruitment/src +16 dirs

160 symbols | 21 files | 67% cohesion

## When to Use

Use this skill when working on files in:
- `hr/src/employee.rs`
- `hr/src/numbering.rs`
- `hr_assets/src/rules.rs`
- `hr_attendance/src/rules.rs`
- `hr_benefits/src/rules.rs`
- `hr_career/src/rules.rs`
- `hr_compensation/src/rules.rs`
- `hr_documents/src/rules.rs`
- `hr_expense/src/receipt.rs`
- `hr_insurance/src/rules.rs`
- `hr_leave/src/request.rs`
- `hr_leave/src/rules.rs`
- `hr_loan/src/rules.rs`
- `hr_onboarding/src/rules.rs`
- `hr_payroll/src/rules.rs`
- `hr_performance/src/rules.rs`
- `hr_recruitment/src/common.rs`
- `hr_recruitment/src/rules.rs`
- `hr_recruitment/src/setup.rs`
- `hr_training/src/rules.rs`
- `hr_travel/src/rules.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr/src/employee.rs` | Clone |
| `hr/src/numbering.rs` | Debug |
| `hr_assets/src/rules.rs` | Eq, Copy, PartialEq |
| `hr_attendance/src/rules.rs` | start, from, end, gaps, worked, ... |
| `hr_benefits/src/rules.rs` | max_dependents, allow_children, relations, Spouse, dependents_fit_the_window, ... |
| `hr_career/src/rules.rs` | any, placement, wage, job_or_position, grade, ... |
| `hr_compensation/src/rules.rs` | Serialize |
| `hr_documents/src/rules.rs` | DueSoon, Expiry, Ok, Expired |
| `hr_expense/src/receipt.rs` | date, amount, Suggestion, merchant |
| `hr_insurance/src/rules.rs` | max_children, child_max_age, allow_children, Eligibility, allow_spouse, ... |
| `hr_leave/src/request.rs` | Step, Hr, step_of, Manager, request |
| `hr_leave/src/rules.rs` | pending, allocated, Whole, Morning, Kind, ... |
| `hr_loan/src/rules.rs` | Flat, Reducing, Method |
| `hr_onboarding/src/rules.rs` | run_status, RunStatus, Todo, open_gate_tasks, Waived, ... |
| `hr_payroll/src/rules.rs` | amount, kind, ComponentTotal |
| `hr_performance/src/rules.rs` | goal, manager, check, peer, peer, ... |
| `hr_recruitment/src/common.rs` | stage, kind_of |
| `hr_recruitment/src/rules.rs` | Interview, weight, text, Rejected, Offer, ... |
| `hr_recruitment/src/setup.rs` | CriterionInput, name, weight |
| `hr_training/src/rules.rs` | Seat, seat, Enrolled, capacity, seats_run_out_and_people_wait, ... |
| `hr_travel/src/rules.rs` | Leg, depart, arrive |

## Entry Points

- `hr_recruitment/src/rules.rs::a_score_is_the_weighted_mean_and_every_criterion_must_be_rated`
- `hr_recruitment/src/rules.rs::criteria_weights_must_add_up_to_exactly_100`

## Connected Communities

- **hr/src +23 dirs** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-29")
explore(operation:"context", task:"understand hr_recruitment/src +16 dirs", format:"gcx")
relations(operation:"usages", target:{symbol:"hr_recruitment/src/rules.rs::a_score_is_the_weighted_mean_and_every_criterion_must_be_rated"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
