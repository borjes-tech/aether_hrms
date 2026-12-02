---
name: gortex-hr-payroll-src-require-admin
description: "Work in the hr_payroll/src · require_admin area — 205 symbols across 6 files (78% cohesion)"
---

# hr_payroll/src · require_admin

205 symbols | 6 files | 78% cohesion

## When to Use

Use this skill when working on files in:
- `hr_payroll/src/calc.rs`
- `hr_payroll/src/common.rs`
- `hr_payroll/src/correction.rs`
- `hr_payroll/src/library.rs`
- `hr_payroll/src/run.rs`
- `hr_payroll/src/setup.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr_payroll/src/calc.rs` | hash, kernel_calculates, definition, check_in_kernel |
| `hr_payroll/src/common.rs` | new_code, actor, name, require_clerk, given, ... |
| `hr_payroll/src/correction.rs` | employee_4, employee_2, Correct, employee_1, input, ... |
| `hr_payroll/src/library.rs` | code, version, input, valid_from, OtherIncome, ... |
| `hr_payroll/src/run.rs` | period_start, input, create_run, name, cancel, ... |
| `hr_payroll/src/setup.rs` | NewStructure, parse_stored, email_payslip, assign, version, ... |

## Connected Communities

- **hr/src +23 dirs** (15 cross-edges)
- **hr_payroll/src · int** (4 cross-edges)
- **hr_payroll/src · day** (3 cross-edges)
- **hr/src +15 dirs** (3 cross-edges)
- **hr_payroll/src · record_payment** (2 cross-edges)
- **hr_payroll/src · split** (1 cross-edges)
- **hr_payroll/src · a_stored_structure_names_its_in…** (1 cross-edges)
- **hr_payroll/src · store_pack** (1 cross-edges)
- **hr_payroll/src · batch_job** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-1")
explore(operation:"context", task:"understand hr_payroll/src · require_admin", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
