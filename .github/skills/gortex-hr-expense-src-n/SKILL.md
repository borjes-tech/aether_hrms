---
name: gortex-hr-expense-src-n
description: "Work in the hr_expense/src · n area — 197 symbols across 6 files (85% cohesion)"
---

# hr_expense/src · n

197 symbols | 6 files | 85% cohesion

## When to Use

Use this skill when working on files in:
- `hr_expense/src/advance.rs`
- `hr_expense/src/common.rs`
- `hr_expense/src/decision.rs`
- `hr_expense/src/report.rs`
- `hr_expense/src/rules.rs`
- `hr_expense/src/setup.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr_expense/src/advance.rs` | due_date, advance, decide, input, purpose, ... |
| `hr_expense/src/common.rs` | code, works_here, decimal_of, field, join, ... |
| `hr_expense/src/decision.rs` | reimburse, report, through_payroll, note, report, ... |
| `hr_expense/src/report.rs` | report_employee, input, reopen_rejected, attach, day, ... |
| `hr_expense/src/rules.rs` | issued, asked, merchant, text, currency, ... |
| `hr_expense/src/setup.rs` | data, new_policy, input, check_category, field, ... |

## Entry Points

- `hr_expense/src/rules.rs::approved_is_never_more_than_claimed_or_the_cap`
- `hr_expense/src/rules.rs::advances_are_used_in_their_own_currency_up_to_what_is_left`
- `hr_expense/src/report.rs::submit`
- `hr_expense/src/decision.rs::approve`
- `hr_expense/src/rules.rs::limits_look_at_what_was_already_claimed_in_the_period`

## Connected Communities

- **hr/src +23 dirs** (10 cross-edges)
- **hr/src +15 dirs** (10 cross-edges)
- **hr_expense/src · already** (2 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-57")
explore(operation:"context", task:"understand hr_expense/src · n", format:"gcx")
relations(operation:"usages", target:{symbol:"hr_expense/src/rules.rs::approved_is_never_more_than_claimed_or_the_cap"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
