---
name: gortex-hr-src-23-dirs
description: "Work in the hr/src +23 dirs area — 542 symbols across 85 files (60% cohesion)"
---

# hr/src +23 dirs

542 symbols | 85 files | 60% cohesion

## When to Use

Use this skill when working on files in:
- `hr/src/catalog.rs`
- `hr/src/demo.rs`
- `hr/src/department.rs`
- `hr/src/employee.rs`
- `hr/src/employment.rs`
- `hr/src/grade.rs`
- `hr/src/people.rs`
- `hr/src/position.rs`
- `hr/src/rank.rs`
- `hr/src/reports.rs`
- `hr/src/settings.rs`
- `hr_approvals/src/team.rs`
- `hr_assets/src/assets.rs`
- `hr_assets/src/common.rs`
- `hr_attendance/src/common.rs`
- `hr_attendance/src/correction.rs`
- `hr_attendance/src/day.rs`
- `hr_attendance/src/demo.rs`
- `hr_attendance/src/kiosk.rs`
- `hr_attendance/src/overtime.rs`
- `hr_attendance/src/presence.rs`
- `hr_attendance/src/requests.rs`
- `hr_attendance/src/setup.rs`
- `hr_benefits/src/claims.rs`
- `hr_benefits/src/common.rs`
- `hr_career/src/change.rs`
- `hr_career/src/grade.rs`
- `hr_career/src/letter.rs`
- `hr_compensation/src/adjust.rs`
- `hr_compensation/src/gratuity.rs`
- `hr_documents/src/banks.rs`
- `hr_documents/src/common.rs`
- `hr_documents/src/docs.rs`
- `hr_documents/src/migrate.rs`
- `hr_enrollment/src/common.rs`
- `hr_enrollment/src/enrollment.rs`
- `hr_enrollment/src/policy.rs`
- `hr_enrollment/src/rules.rs`
- `hr_expense/src/advance.rs`
- `hr_expense/src/decision.rs`
- `hr_expense/src/report.rs`
- `hr_fleet/src/common.rs`
- `hr_fleet/src/lib.rs`
- `hr_grievance/src/cases.rs`
- `hr_insurance/src/common.rs`
- `hr_insurance/src/enrolments.rs`
- `hr_insurance/src/policies.rs`
- `hr_insurance/src/preauth.rs`
- `hr_insurance/src/premiums.rs`
- `hr_insurance/src/reports.rs`
- `hr_leave/src/demo.rs`
- `hr_leave/src/ledger.rs`
- `hr_leave/src/request.rs`
- `hr_leave/src/setup.rs`
- `hr_loan/src/loans.rs`
- `hr_onboarding/src/departure.rs`
- `hr_onboarding/src/exit.rs`
- `hr_onboarding/src/rules.rs`
- `hr_onboarding/src/run.rs`
- `hr_onboarding/src/setup.rs`
- `hr_payroll/src/approval.rs`
- `hr_payroll/src/library.rs`
- `hr_payroll/src/review.rs`
- `hr_payroll/src/run.rs`
- `hr_payroll/src/setup.rs`
- `hr_performance/src/cycle.rs`
- `hr_performance/src/extras.rs`
- `hr_recruitment/src/application.rs`
- `hr_recruitment/src/common.rs`
- `hr_recruitment/src/demo.rs`
- `hr_recruitment/src/extras.rs`
- `hr_recruitment/src/interview.rs`
- `hr_recruitment/src/library.rs`
- `hr_recruitment/src/offer.rs`
- `hr_recruitment/src/opening.rs`
- `hr_recruitment/src/rules.rs`
- `hr_recruitment/src/setup.rs`
- `hr_referral/src/common.rs`
- `hr_timesheet/src/lib.rs`
- `hr_training/src/common.rs`
- `hr_training/src/course.rs`
- `hr_training/src/enrol.rs`
- `hr_travel/src/common.rs`
- `hr_travel/src/trip.rs`
- `hr_workforce/src/requisition.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr/src/catalog.rs` | list_named, all, name, ensure_named, model, ... |
| `hr/src/demo.rs` | demo_departments, count, check_grade_ladder, count, demo_grades, ... |
| `hr/src/department.rs` | input, counts, build, build_tree, create_for_demo, ... |
| `hr/src/employee.rs` | input, place_hold, check_holds, rehire, input, ... |
| `hr/src/employment.rs` | ending_soon, data, input, apply_due, auto_manager, ... |
| `hr/src/grade.rs` | change_grade, ladder, by_code, run_migrate_grades, all, ... |
| `hr/src/people.rs` | set_skills, input |
| `hr/src/position.rs` | without_pay, input, holder_counts, open_positions, position, ... |
| `hr/src/rank.rs` | grade_rank, code |
| `hr/src/reports.rs` | days, days, birthdays, probation_ending |
| `hr/src/settings.rs` | input, save |
| `hr_approvals/src/team.rs` | manager, reports_of |
| `hr_assets/src/assets.rs` | nightly, input, outstanding, input, seed_categories, ... |
| `hr_assets/src/common.rs` | employee, id |
| `hr_attendance/src/common.rs` | require_admin, today_date, employee, is_admin, id, ... |
| `hr_attendance/src/correction.rs` | correction, input, Decide, cancel, id, ... |
| `hr_attendance/src/day.rs` | lock, input, present_employees, override_day, input, ... |
| `hr_attendance/src/demo.rs` | count, demo_locations, demo_shifts, count |
| `hr_attendance/src/kiosk.rs` | input, set_pin |
| `hr_attendance/src/overtime.rs` | minutes, settle, input, decide, input, ... |
| `hr_attendance/src/presence.rs` | require_admin_only, set_mode, input |
| `hr_attendance/src/requests.rs` | input, input, decide_attendance, today, approve, ... |
| `hr_attendance/src/setup.rs` | edit_location, new_location, create_location_for_demo, assign, input, ... |
| `hr_benefits/src/claims.rs` | payroll_plans, plan, employee, on_left, received, ... |
| `hr_benefits/src/common.rs` | employee, id |
| `hr_career/src/change.rs` | input, list |
| `hr_career/src/grade.rs` | run_migrate_grades |
| `hr_career/src/letter.rs` | seed_templates |
| `hr_compensation/src/adjust.rs` | is_off, input, cancel, code, code_row, ... |
| `hr_compensation/src/gratuity.rs` | cancel, input |
| `hr_documents/src/banks.rs` | input, name, ensure_bank_named, branches_list, ensure_branch_named, ... |
| `hr_documents/src/common.rs` | today_date, id, employee |
| `hr_documents/src/docs.rs` | find_relation_by_name, seed_relation_rows, expiring, input, relations_list, ... |
| `hr_documents/src/migrate.rs` | run_migrate_links |
| `hr_enrollment/src/common.rs` | Id, id |
| `hr_enrollment/src/enrollment.rs` | save_settings, input, list, input |
| `hr_enrollment/src/policy.rs` | for_link |
| `hr_enrollment/src/rules.rs` | Record |
| `hr_expense/src/advance.rs` | nightly |
| `hr_expense/src/decision.rs` | input, waiting, reject |
| `hr_expense/src/report.rs` | input, full |
| `hr_fleet/src/common.rs` | require_admin |
| `hr_fleet/src/lib.rs` | input, on_left, assign, received, input, ... |
| `hr_grievance/src/cases.rs` | seed_categories |
| `hr_insurance/src/common.rs` | employee, id |
| `hr_insurance/src/enrolments.rs` | day, close, id |
| `hr_insurance/src/policies.rs` | cancel, input, nightly |
| `hr_insurance/src/preauth.rs` | expire_due |
| `hr_insurance/src/premiums.rs` | received, on_payroll |
| `hr_insurance/src/reports.rs` | currency, add, dependants_coverage, input, Money, ... |
| `hr_leave/src/demo.rs` | demo_leave_types, count |
| `hr_leave/src/ledger.rs` | entries, employee, today, record_expiry, leave_type, ... |
| `hr_leave/src/request.rs` | search, input, input, leave_on, input, ... |
| `hr_leave/src/setup.rs` | seed_types, create_for_demo, input, input, new_type |
| `hr_loan/src/loans.rs` | statement, waiting, input |
| `hr_onboarding/src/departure.rs` | tick, checklist, departure_id |
| `hr_onboarding/src/exit.rs` | input, departure, get_interview, existing_sources, interview_of_departure, ... |
| `hr_onboarding/src/rules.rs` | lines, net_settlement, the_net_settlement_is_payables_less_receivables |
| `hr_onboarding/src/run.rs` | include_done, tasks_for_me, reassign, late_open_tasks, my_task_ids, ... |
| `hr_onboarding/src/setup.rs` | id, new_template, input, seed_reasons, template_with_steps |
| `hr_payroll/src/approval.rs` | requests_of, run |
| `hr_payroll/src/library.rs` | start, code, year, employees, year, ... |
| `hr_payroll/src/review.rs` | slips_of, run |
| `hr_payroll/src/run.rs` | unverified_packs, run |
| `hr_payroll/src/setup.rs` | code, version, packs_of, pays_suspended, periods_per_year, ... |
| `hr_performance/src/cycle.rs` | requests |
| `hr_performance/src/extras.rs` | template_for, person, skill_matrix, input, fallback |
| `hr_recruitment/src/application.rs` | live, withdraw, referrer, apply, opening, ... |
| `hr_recruitment/src/common.rs` | stage, sequence_of, stage_of_kind, is_manager, field, ... |
| `hr_recruitment/src/demo.rs` | count, count, demo_stages, demo_reject_reasons |
| `hr_recruitment/src/extras.rs` | a_callback_without_a_reference_is_ignored, allowed, input, read_file, text, ... |
| `hr_recruitment/src/interview.rs` | no_show, input, overlaps, field, submit, ... |
| `hr_recruitment/src/library.rs` | make_template, apply_from_site, from_template, input, career_list, ... |
| `hr_recruitment/src/offer.rs` | input, input, input, send, withdraw, ... |
| `hr_recruitment/src/opening.rs` | refresh_filled, open, change, input, this, ... |
| `hr_recruitment/src/rules.rs` | text, as_str, parse |
| `hr_recruitment/src/setup.rs` | input, seed_stages_for_demo, new_round, input, seed, ... |
| `hr_referral/src/common.rs` | employee, id |
| `hr_timesheet/src/lib.rs` | input, waiting, log_time |
| `hr_training/src/common.rs` | employee, id |
| `hr_training/src/course.rs` | input, input, change_course, cancel_session |
| `hr_training/src/enrol.rs` | valid_certificate, mandatory_gaps, person, nightly, today, ... |
| `hr_travel/src/common.rs` | employee, id |
| `hr_travel/src/trip.rs` | input, waiting, list |
| `hr_workforce/src/requisition.rs` | open_hiring, list, input, input, sync_all |

## Connected Communities

- **hr/src +15 dirs** (101 cross-edges)
- **hr_attendance/src · compute** (9 cross-edges)
- **hr_expense/src · n** (8 cross-edges)
- **hr_onboarding/src · employee** (8 cross-edges)
- **hr_insurance/src · decimal_of** (6 cross-edges)
- **hr_recruitment/src +16 dirs** (4 cross-edges)
- **hr_enrollment/src · get** (4 cross-edges)
- **hr_assets/src +1 dirs** (4 cross-edges)
- **hr_training/src · enrol** (4 cross-edges)
- **hr_payroll/src · int** (3 cross-edges)
- **hr_timesheet/src · my_id** (3 cross-edges)
- **hr_recruitment/src · an_interview_waits_for_enough_f…** (3 cross-edges)
- **hr_benefits/src +1 dirs** (3 cross-edges)
- **hr_performance/src +1 dirs** (3 cross-edges)
- **hr_recruitment/src · seats_come_from_the_headcount_n…** (3 cross-edges)
- **hr_compensation/src · add** (3 cross-edges)
- **hr_attendance/src · weigh** (2 cross-edges)
- **hr_leave/src · d** (2 cross-edges)
- **hr/src · bare** (2 cross-edges)
- **hr_compensation/src · d** (2 cross-edges)
- **hr_travel/src · submit** (2 cross-edges)
- **hr/src · statuses_move_only_along_the_al…** (2 cross-edges)
- **hr/src · board** (2 cross-edges)
- **hr_recruitment/src · apply_resume** (2 cross-edges)
- **hr_loan/src · me_id** (2 cross-edges)
- **hr_recruitment/src · optional_decimal** (2 cross-edges)
- **hr/src · wage_of** (1 cross-edges)
- **hr_recruitment/src · fill** (1 cross-edges)
- **hr_attendance/src · new_code** (1 cross-edges)
- **hr_documents/src · ChangeBank** (1 cross-edges)
- **hr/src · check_rank** (1 cross-edges)
- **hr_recruitment/src · too_slow** (1 cross-edges)
- **hr/src · check_job_grade** (1 cross-edges)
- **hr_training/src · standing_warns_before_it_lapses** (1 cross-edges)
- **hr_recruitment/src · check_move** (1 cross-edges)
- **hr_documents/src · expiry_windows** (1 cross-edges)
- **hr_fleet/src** (1 cross-edges)
- **hr_workforce/src · ask** (1 cross-edges)
- **hr_leave/src · new_code** (1 cross-edges)
- **hr_career/src +4 dirs** (1 cross-edges)
- **hr_documents/src · list_for** (1 cross-edges)
- **hr_loan/src · apply** (1 cross-edges)
- **hr_leave/src · Bucket** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-48")
explore(operation:"context", task:"understand hr/src +23 dirs", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
