---
name: gortex-hr-leave-src-16-dirs
description: "Work in the hr_leave/src +16 dirs area — 136 symbols across 29 files (80% cohesion)"
---

# hr_leave/src +16 dirs

136 symbols | 29 files | 80% cohesion

## When to Use

Use this skill when working on files in:
- `hr/src/employee.rs`
- `hr/src/overview.rs`
- `hr/src/reports.rs`
- `hr_approvals/src/team.rs`
- `hr_assets/src/assets.rs`
- `hr_attendance/src/day.rs`
- `hr_attendance/src/presence.rs`
- `hr_career/src/change.rs`
- `hr_compensation/src/adjust.rs`
- `hr_enrollment/src/enrollment.rs`
- `hr_grievance/src/cases.rs`
- `hr_insurance/src/reports.rs`
- `hr_leave/src/extra.rs`
- `hr_leave/src/ledger.rs`
- `hr_leave/src/plan.rs`
- `hr_leave/src/request.rs`
- `hr_onboarding/src/departure.rs`
- `hr_onboarding/src/run.rs`
- `hr_onboarding/src/setup.rs`
- `hr_payroll/src/export.rs`
- `hr_payroll/src/setup.rs`
- `hr_performance/src/cycle.rs`
- `hr_recruitment/src/application.rs`
- `hr_recruitment/src/interview.rs`
- `hr_recruitment/src/opening.rs`
- `hr_training/src/course.rs`
- `hr_training/src/enrol.rs`
- `hr_travel/src/trip.rs`
- `hr_workforce/src/requisition.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr/src/employee.rs` | filter, order, offset, status, search_fields, ... |
| `hr/src/overview.rs` | limit, filters, chart, segment, filters, ... |
| `hr/src/reports.rs` | headcount, Scope, to, depth, format, ... |
| `hr_approvals/src/team.rs` | DrillInput, filters, limit, BoardInput, chart, ... |
| `hr_assets/src/assets.rs` | employee, category, Search, OfEmployee, state |
| `hr_attendance/src/day.rs` | employee, EmployeeDays, MyDays, from, from, ... |
| `hr_attendance/src/presence.rs` | Day, date |
| `hr_career/src/change.rs` | OfEmployee, state, Search, employee, employee |
| `hr_compensation/src/adjust.rs` | OfEmployee, employee |
| `hr_enrollment/src/enrollment.rs` | filter, text, status, Search |
| `hr_grievance/src/cases.rs` | overdue, Search, state |
| `hr_insurance/src/reports.rs` | premium, count, Sums, employee, claims, ... |
| `hr_leave/src/extra.rs` | Mine, employee |
| `hr_leave/src/ledger.rs` | on, AssistantBalances, YearlyRun, year, leave_type |
| `hr_leave/src/plan.rs` | RunOn, on |
| `hr_leave/src/request.rs` | limit, employee, OfEmployee, state, Search, ... |
| `hr_onboarding/src/departure.rs` | status, Search |
| `hr_onboarding/src/run.rs` | kind, Mine, employee, status, Search, ... |
| `hr_onboarding/src/setup.rs` | kind, Search |
| `hr_payroll/src/export.rs` | format, MineExport |
| `hr_payroll/src/setup.rs` | ForEmployee, employee, company, ForCompany |
| `hr_performance/src/cycle.rs` | cycle, employee, Search |
| `hr_recruitment/src/application.rs` | status, stage, Search, opening |
| `hr_recruitment/src/interview.rs` | ForApplication, application |
| `hr_recruitment/src/opening.rs` | status, Search |
| `hr_training/src/course.rs` | state, department, year, course, SessionSearch, ... |
| `hr_training/src/enrol.rs` | employee, session, state, Search |
| `hr_travel/src/trip.rs` | state, Search, employee |
| `hr_workforce/src/requisition.rs` | state, Search, position |

## How to Explore

```
analyze(operation:"communities", id:"community-33")
explore(operation:"context", task:"understand hr_leave/src +16 dirs", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
