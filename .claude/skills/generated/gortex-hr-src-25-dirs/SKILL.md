---
name: gortex-hr-src-25-dirs
description: "Work in the hr/src +25 dirs area — 819 symbols across 89 files (84% cohesion)"
---

# hr/src +25 dirs

819 symbols | 89 files | 84% cohesion

## When to Use

Use this skill when working on files in:
- `hr/src/catalog.rs`
- `hr/src/demo.rs`
- `hr/src/department.rs`
- `hr/src/employee.rs`
- `hr/src/employment.rs`
- `hr/src/grade.rs`
- `hr/src/numbering.rs`
- `hr/src/people.rs`
- `hr/src/position.rs`
- `hr/src/reports.rs`
- `hr/src/settings.rs`
- `hr_approvals/src/lib.rs`
- `hr_assets/src/assets.rs`
- `hr_assistant/src/lib.rs`
- `hr_attendance/src/correction.rs`
- `hr_attendance/src/day.rs`
- `hr_attendance/src/demo.rs`
- `hr_attendance/src/kiosk.rs`
- `hr_attendance/src/overtime.rs`
- `hr_attendance/src/presence.rs`
- `hr_attendance/src/punch.rs`
- `hr_attendance/src/requests.rs`
- `hr_attendance/src/setup.rs`
- `hr_benefits/src/claims.rs`
- `hr_career/src/change.rs`
- `hr_career/src/letter.rs`
- `hr_compensation/src/adjust.rs`
- `hr_compensation/src/gratuity.rs`
- `hr_compensation/src/withhold.rs`
- `hr_config/src/lib.rs`
- `hr_documents/src/banks.rs`
- `hr_documents/src/docs.rs`
- `hr_enrollment/src/common.rs`
- `hr_enrollment/src/policy.rs`
- `hr_enrollment/src/portal.rs`
- `hr_expense/src/advance.rs`
- `hr_expense/src/decision.rs`
- `hr_expense/src/report.rs`
- `hr_expense/src/setup.rs`
- `hr_fleet/src/lib.rs`
- `hr_grievance/src/cases.rs`
- `hr_insurance/src/claims.rs`
- `hr_insurance/src/enrolments.rs`
- `hr_insurance/src/payments.rs`
- `hr_insurance/src/policies.rs`
- `hr_insurance/src/preauth.rs`
- `hr_insurance/src/premiums.rs`
- `hr_insurance/src/reports.rs`
- `hr_leave/src/approver.rs`
- `hr_leave/src/demo.rs`
- `hr_leave/src/extra.rs`
- `hr_leave/src/ledger.rs`
- `hr_leave/src/plan.rs`
- `hr_leave/src/request.rs`
- `hr_leave/src/setup.rs`
- `hr_loan/src/loans.rs`
- `hr_onboarding/src/departure.rs`
- `hr_onboarding/src/exit.rs`
- `hr_onboarding/src/run.rs`
- `hr_onboarding/src/setup.rs`
- `hr_payroll/src/bank_file.rs`
- `hr_payroll/src/correction.rs`
- `hr_payroll/src/email.rs`
- `hr_payroll/src/explain.rs`
- `hr_payroll/src/export.rs`
- `hr_payroll/src/library.rs`
- `hr_payroll/src/pack_view.rs`
- `hr_payroll/src/review.rs`
- `hr_payroll/src/run.rs`
- `hr_payroll/src/setup.rs`
- `hr_performance/src/cycle.rs`
- `hr_performance/src/extras.rs`
- `hr_performance/src/goals.rs`
- `hr_performance/src/skills.rs`
- `hr_recruitment/src/application.rs`
- `hr_recruitment/src/demo.rs`
- `hr_recruitment/src/extras.rs`
- `hr_recruitment/src/interview.rs`
- `hr_recruitment/src/library.rs`
- `hr_recruitment/src/offer.rs`
- `hr_recruitment/src/opening.rs`
- `hr_recruitment/src/setup.rs`
- `hr_referral/src/referrals.rs`
- `hr_timesheet/src/lib.rs`
- `hr_training/src/course.rs`
- `hr_training/src/enrol.rs`
- `hr_travel/src/trip.rs`
- `hr_workforce/src/plan.rs`
- `hr_workforce/src/requisition.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr/src/catalog.rs` | code, address, name, timezone, id, ... |
| `hr/src/demo.rs` | count_of, count, input, DemoCount |
| `hr/src/department.rs` | root, Id, id, Tree |
| `hr/src/employee.rs` | reason, input, LinkMe, id, key, ... |
| `hr/src/employment.rs` | Snapshot, id, Days, employee, on, ... |
| `hr/src/grade.rs` | Code, id, Change, fields, id, ... |
| `hr/src/numbering.rs` | employment_type, hire_date, PreviewIn, Id, department, ... |
| `hr/src/people.rs` | ForEmployee, Skills, add, Id, remove, ... |
| `hr/src/position.rs` | id, id, apply_to_holders, Vacancies, department, ... |
| `hr/src/reports.rs` | days, Days |
| `hr/src/settings.rs` | default_notice_days, minimum_working_age, pay_mode, manager_rank_rule, probation_alert_days, ... |
| `hr_approvals/src/lib.rs` | RejectItem, id, Key, id, note |
| `hr_assets/src/assets.rs` | employee, Id, Who, id |
| `hr_assistant/src/lib.rs` | Name, name |
| `hr_attendance/src/correction.rs` | proposed_in, proposed_out, input, kind, work_date, ... |
| `hr_attendance/src/day.rs` | reason, Lock, department, employee, from, ... |
| `hr_attendance/src/demo.rs` | input, count_of, count, DemoCount |
| `hr_attendance/src/kiosk.rs` | SetPin, employee_no, KioskPunch, client_ref, pin, ... |
| `hr_attendance/src/overtime.rs` | Range, from_min, NewRule, employee, status, ... |
| `hr_attendance/src/presence.rs` | note, mode, date, SetMode, employee |
| `hr_attendance/src/punch.rs` | punches, Mine, limit, direction, ts, ... |
| `hr_attendance/src/requests.rs` | id, note, Id, Decide, id |
| `hr_attendance/src/setup.rs` | employees, rotation, name, valid_to, ShiftByDepartment, ... |
| `hr_benefits/src/claims.rs` | carrier, name, end_date, start_date, policy_number, ... |
| `hr_career/src/change.rs` | Id, id |
| `hr_career/src/letter.rs` | Accept, id |
| `hr_compensation/src/adjust.rs` | through, CodeNeed, Lock, kind, Id, ... |
| `hr_compensation/src/gratuity.rs` | Id, id |
| `hr_compensation/src/withhold.rs` | id, Id |
| `hr_config/src/lib.rs` | Id, id, fields, id, Change |
| `hr_documents/src/banks.rs` | BranchList, Id, bank, all, id |
| `hr_documents/src/docs.rs` | Id, name, Payees, employee, Who, ... |
| `hr_enrollment/src/common.rs` | Empty |
| `hr_enrollment/src/policy.rs` | Token, token, id, fields, Change |
| `hr_enrollment/src/portal.rs` | token, Token |
| `hr_expense/src/advance.rs` | Decide, note, approve, id |
| `hr_expense/src/decision.rs` | amount, id, note, line, approved, ... |
| `hr_expense/src/report.rs` | content_base64, name, reason, id, settlement_currency, ... |
| `hr_expense/src/setup.rs` | Change, fields, id |
| `hr_fleet/src/lib.rs` | vehicle, employee, Assign, days, Id, ... |
| `hr_grievance/src/cases.rs` | id, Id |
| `hr_insurance/src/claims.rs` | employee, id, amount, description, id, ... |
| `hr_insurance/src/enrolments.rs` | id, EndIn, on, relationship, date_of_birth, ... |
| `hr_insurance/src/payments.rs` | method, external_ref, external_ref, id, Id, ... |
| `hr_insurance/src/policies.rs` | id, Id |
| `hr_insurance/src/preauth.rs` | valid_until, approve, Id, approved_amount, id, ... |
| `hr_insurance/src/premiums.rs` | Month, month |
| `hr_insurance/src/reports.rs` | from, ClaimsIn, to, state |
| `hr_leave/src/approver.rs` | SetApprover, department, start_date, NewPeriod, name, ... |
| `hr_leave/src/demo.rs` | input, DemoCount, count, count_of |
| `hr_leave/src/extra.rs` | leave_type, leave_type, reason, Id, employee, ... |
| `hr_leave/src/ledger.rs` | on, days, days, BulkGrant, valid_from, ... |
| `hr_leave/src/plan.rs` | leave_type, employee, id, NewPlan, date_to, ... |
| `hr_leave/src/request.rs` | Ask, Summary, id, end_date, from, ... |
| `hr_leave/src/setup.rs` | Id, fields, id, Change, id |
| `hr_loan/src/loans.rs` | Ask, reference, amount, employee, Foreclose, ... |
| `hr_onboarding/src/departure.rs` | id, id, Cancel, override_reason, reason, ... |
| `hr_onboarding/src/exit.rs` | Id, leave_daily_rate, id, gratuity_rule, notice_daily_rate, ... |
| `hr_onboarding/src/run.rs` | id, user, start_date, owner, id, ... |
| `hr_onboarding/src/setup.rs` | Id, id |
| `hr_payroll/src/bank_file.rs` | Bank, run |
| `hr_payroll/src/correction.rs` | format, Summary, run |
| `hr_payroll/src/email.rs` | id, Id |
| `hr_payroll/src/explain.rs` | Id, id |
| `hr_payroll/src/export.rs` | id, format, RunExport, format, SlipExport, ... |
| `hr_payroll/src/library.rs` | code, Review, ByDepartment, on, department, ... |
| `hr_payroll/src/pack_view.rs` | Id, id |
| `hr_payroll/src/review.rs` | run, threshold, Review |
| `hr_payroll/src/run.rs` | id, Start, id, batch_size, Id, ... |
| `hr_payroll/src/setup.rs` | Code, tags, PackUse, id, pack, ... |
| `hr_performance/src/cycle.rs` | reviewer, appraisal, Open, id, Review, ... |
| `hr_performance/src/extras.rs` | limit, cycle, Cycle, description, Id, ... |
| `hr_performance/src/goals.rs` | Id, id, Mine, employee, cycle |
| `hr_performance/src/skills.rs` | employee, History, skill, Who, Job, ... |
| `hr_recruitment/src/application.rs` | reason, id, id, phone, email, ... |
| `hr_recruitment/src/demo.rs` | input, count_of, count, DemoCount |
| `hr_recruitment/src/extras.rs` | body, id, Id, input, term_3, ... |
| `hr_recruitment/src/interview.rs` | panel_size, rating, comment, id, id, ... |
| `hr_recruitment/src/library.rs` | NewTemplate, currency, body, NewTerm, intro, ... |
| `hr_recruitment/src/offer.rs` | id, Id, accepted, Response, Complete, ... |
| `hr_recruitment/src/opening.rs` | reason, fields, New, Id, panel, ... |
| `hr_recruitment/src/setup.rs` | criteria, Round, min_panelists, min_average, input, ... |
| `hr_referral/src/referrals.rs` | id, Id |
| `hr_timesheet/src/lib.rs` | Id, date, hours, Log, note, ... |
| `hr_training/src/course.rs` | Change, id, Id, fields, id |
| `hr_training/src/enrol.rs` | Id, id |
| `hr_travel/src/trip.rs` | Id, amount, CostForm, id, id, ... |
| `hr_workforce/src/plan.rs` | position, cost_per_hire, id, id, planned_hires, ... |
| `hr_workforce/src/requisition.rs` | Id, id |

## How to Explore

```
analyze(operation:"communities", id:"community-47")
explore(operation:"context", task:"understand hr/src +25 dirs", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
