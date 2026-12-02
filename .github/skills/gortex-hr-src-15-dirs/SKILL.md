---
name: gortex-hr-src-15-dirs
description: "Work in the hr/src +15 dirs area — 465 symbols across 51 files (67% cohesion)"
---

# hr/src +15 dirs

465 symbols | 51 files | 67% cohesion

## When to Use

Use this skill when working on files in:
- `hr/src/catalog.rs`
- `hr/src/common.rs`
- `hr/src/demo.rs`
- `hr/src/department.rs`
- `hr/src/employee.rs`
- `hr/src/employment.rs`
- `hr/src/grade.rs`
- `hr/src/numbering.rs`
- `hr/src/overview.rs`
- `hr/src/people.rs`
- `hr/src/position.rs`
- `hr/src/rank.rs`
- `hr/src/reports.rs`
- `hr/src/settings.rs`
- `hr_assets/src/assets.rs`
- `hr_attendance/src/day.rs`
- `hr_attendance/src/kiosk.rs`
- `hr_attendance/src/overtime.rs`
- `hr_attendance/src/presence.rs`
- `hr_attendance/src/punch.rs`
- `hr_attendance/src/setup.rs`
- `hr_benefits/src/claims.rs`
- `hr_benefits/src/rules.rs`
- `hr_career/src/change.rs`
- `hr_compensation/src/adjust.rs`
- `hr_compensation/src/common.rs`
- `hr_documents/src/docs.rs`
- `hr_insurance/src/payments.rs`
- `hr_leave/src/approver.rs`
- `hr_leave/src/common.rs`
- `hr_leave/src/extra.rs`
- `hr_leave/src/ledger.rs`
- `hr_leave/src/plan.rs`
- `hr_leave/src/request.rs`
- `hr_leave/src/rules.rs`
- `hr_leave/src/setup.rs`
- `hr_loan/src/common.rs`
- `hr_loan/src/loans.rs`
- `hr_onboarding/src/exit.rs`
- `hr_onboarding/src/rules.rs`
- `hr_payroll/src/bank_file.rs`
- `hr_payroll/src/correction.rs`
- `hr_payroll/src/explain.rs`
- `hr_payroll/src/export.rs`
- `hr_payroll/src/library.rs`
- `hr_payroll/src/review.rs`
- `hr_payroll/src/setup.rs`
- `hr_performance/src/rules.rs`
- `hr_recruitment/src/setup.rs`
- `hr_training/src/course.rs`
- `hr_workforce/src/requisition.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr/src/catalog.rs` | edit_location, row, input, code, kind, ... |
| `hr/src/common.rs` | data, T, explain, given, follow_name, ... |
| `hr/src/demo.rs` | count, demo_work_locations |
| `hr/src/department.rs` | change_department, input, headcount, current, data, ... |
| `hr/src/employee.rs` | acting_employee, existing, profile, input, hire, ... |
| `hr/src/employment.rs` | employee, input, terms, day, pay_mode, ... |
| `hr/src/grade.rs` | input, new_grade, require_hr |
| `hr/src/numbering.rs` | seed_default |
| `hr/src/overview.rs` | value, v, key, today, resolve_period |
| `hr/src/people.rs` | fields, input, save_private, new_dependent, data, ... |
| `hr/src/position.rs` | position, after, holders, change_position, seats, ... |
| `hr/src/rank.rs` | equal_ok, explain_rule |
| `hr/src/reports.rs` | turnover_dashboard_data, org_chart_rows, input, input, org_chart_nodes, ... |
| `hr/src/settings.rs` | start, minimum_working_age, default_probation_end, field, int, ... |
| `hr_assets/src/assets.rs` | named, input, history, named_employee |
| `hr_attendance/src/day.rs` | input, named_employee, named, payroll_summary |
| `hr_attendance/src/kiosk.rs` | refused, kiosk, hash, why, employee, ... |
| `hr_attendance/src/overtime.rs` | to, payroll_overtime, employees, from |
| `hr_attendance/src/presence.rs` | presence, day |
| `hr_attendance/src/punch.rs` | person, input, Press, source, latitude, ... |
| `hr_attendance/src/setup.rs` | check_location, department, data, check_shift, department_people, ... |
| `hr_benefits/src/claims.rs` | input, enrol |
| `hr_benefits/src/rules.rs` | text, parse |
| `hr_career/src/change.rs` | named, named_employee |
| `hr_compensation/src/adjust.rs` | named, named_employee |
| `hr_compensation/src/common.rs` | my_employee |
| `hr_documents/src/docs.rs` | except, override_id, override_active, split_of, input, ... |
| `hr_insurance/src/payments.rs` | cancel, input |
| `hr_leave/src/approver.rs` | id, people_i_approve_for, input, set_approver, period_dates, ... |
| `hr_leave/src/common.rs` | today_date, id, require_admin, record, field, ... |
| `hr_leave/src/extra.rs` | approve, person, encashed_in_year, input, cancel_encashment, ... |
| `hr_leave/src/ledger.rs` | input, grant, kind, carry_over, post_once, ... |
| `hr_leave/src/plan.rs` | person, row, level_of, granted_in_year, make_plan, ... |
| `hr_leave/src/request.rs` | named, request, person, cost, request, ... |
| `hr_leave/src/rules.rs` | year, year_bounds, parse, text |
| `hr_leave/src/setup.rs` | change_type, check_type, input, new_block, input, ... |
| `hr_loan/src/common.rs` | employee_id, approver_of |
| `hr_loan/src/loans.rs` | amount, places, asset, input, prod, ... |
| `hr_onboarding/src/exit.rs` | source, name, departure, source, input, ... |
| `hr_onboarding/src/rules.rs` | settlement_sources_are_keyed, kind, source_key, id |
| `hr_payroll/src/bank_file.rs` | rows_of, run_id |
| `hr_payroll/src/correction.rs` | export, input |
| `hr_payroll/src/explain.rs` | input, explain |
| `hr_payroll/src/export.rs` | slip, register, one, slip_row, slip_columns, ... |
| `hr_payroll/src/library.rs` | department, department_people, row, engine_component |
| `hr_payroll/src/review.rs` | row, field, dec, input, review |
| `hr_payroll/src/setup.rs` | country_code_for, org_country_code, company |
| `hr_performance/src/rules.rs` | next |
| `hr_recruitment/src/setup.rs` | criteria_of, round |
| `hr_training/src/course.rs` | check_course, data |
| `hr_workforce/src/requisition.rs` | row, sync_one |

## Entry Points

- `hr_onboarding/src/exit.rs::build`
- `hr/src/employee.rs::change`

## Connected Communities

- **hr/src +23 dirs** (70 cross-edges)
- **hr_leave/src · d** (12 cross-edges)
- **hr_attendance/src · compute** (10 cross-edges)
- **hr_assets/src +1 dirs** (6 cross-edges)
- **hr_benefits/src +1 dirs** (6 cross-edges)
- **hr_loan/src · apply** (5 cross-edges)
- **hr_onboarding/src · employee** (5 cross-edges)
- **hr_payroll/src · request** (4 cross-edges)
- **hr_career/src +4 dirs** (4 cross-edges)
- **hr/src · bare** (3 cross-edges)
- **hr/src · statuses_move_only_along_the_al…** (3 cross-edges)
- **hr_payroll/src · require_admin** (3 cross-edges)
- **hr_leave/src · due_in_year** (2 cross-edges)
- **hr_recruitment/src +16 dirs** (2 cross-edges)
- **hr_documents/src · list_for** (2 cross-edges)
- **hr_workforce/src · time_to_fill_counts_days_and_fi…** (2 cross-edges)
- **hr/src · board** (2 cross-edges)
- **hr_insurance/src · decimal_of** (2 cross-edges)
- **hr_payroll/src · lines_are_kept_compactly_and_re…** (2 cross-edges)
- **hr_compensation/src · add** (2 cross-edges)
- **hr/src · check_rank** (2 cross-edges)
- **hr/src · date_of** (2 cross-edges)
- **hr/src · code_from** (2 cross-edges)
- **hr_loan/src · n** (1 cross-edges)
- **hr_training/src · enrol** (1 cross-edges)
- **hr_leave/src · caps_cut_the_grant_and_never_go…** (1 cross-edges)
- **hr/src · Hire** (1 cross-edges)
- **hr/src · check_job_grade** (1 cross-edges)
- **hr_workforce/src · ask** (1 cross-edges)
- **hr_documents/src · salary_shares_add_to_one_hundred** (1 cross-edges)
- **. +1 dirs · difference** (1 cross-edges)
- **hr_documents/src · require_bank_admin** (1 cross-edges)
- **hr_benefits/src · enrolments_overlap_when_they_sh…** (1 cross-edges)
- **hr_loan/src · parse** (1 cross-edges)
- **hr_payroll/src · split** (1 cross-edges)
- **hr_loan/src · me_id** (1 cross-edges)
- **hr/src · pick_rule** (1 cross-edges)
- **hr_payroll/src · record_payment** (1 cross-edges)
- **hr/src · wage_of** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-12")
explore(operation:"context", task:"understand hr/src +15 dirs", format:"gcx")
relations(operation:"usages", target:{symbol:"hr_onboarding/src/exit.rs::build"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
