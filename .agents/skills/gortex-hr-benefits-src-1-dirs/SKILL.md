---
name: gortex-hr-benefits-src-1-dirs
description: "Work in the hr_benefits/src +1 dirs area — 95 symbols across 5 files (78% cohesion)"
---

# hr_benefits/src +1 dirs

95 symbols | 5 files | 78% cohesion

## When to Use

Use this skill when working on files in:
- `hr_benefits/src/claims.rs`
- `hr_benefits/src/common.rs`
- `hr_benefits/src/rules.rs`
- `hr_payroll/src/common.rs`
- `hr_payroll/src/simulate.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr_benefits/src/claims.rs` | employee, end_enrolment, employee, accrue_month, amount, ... |
| `hr_benefits/src/common.rs` | is_admin, my_employee, record, field, approver_of, ... |
| `hr_benefits/src/rules.rs` | date, parse, text, Payroll, Kind, ... |
| `hr_payroll/src/common.rs` | text, money |
| `hr_payroll/src/simulate.rs` | wage, Simulate, input, simulate, structure, ... |

## Connected Communities

- **hr/src +15 dirs** (7 cross-edges)
- **hr/src +23 dirs** (7 cross-edges)
- **hr_benefits/src · n** (4 cross-edges)
- **hr_payroll/src · request** (1 cross-edges)
- **hr_payroll/src · int** (1 cross-edges)
- **hr_payroll/src · require_admin** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-30")
explore(operation:"context", task:"understand hr_benefits/src +1 dirs", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
