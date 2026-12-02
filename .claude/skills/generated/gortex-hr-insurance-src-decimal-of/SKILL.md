---
name: gortex-hr-insurance-src-decimal-of
description: "Work in the hr_insurance/src · decimal_of area — 179 symbols across 11 files (79% cohesion)"
---

# hr_insurance/src · decimal_of

179 symbols | 11 files | 79% cohesion

## When to Use

Use this skill when working on files in:
- `hr_insurance/src/claims.rs`
- `hr_insurance/src/common.rs`
- `hr_insurance/src/enrolments.rs`
- `hr_insurance/src/migrate.rs`
- `hr_insurance/src/payments.rs`
- `hr_insurance/src/policies.rs`
- `hr_insurance/src/preauth.rs`
- `hr_insurance/src/premiums.rs`
- `hr_insurance/src/reports.rs`
- `hr_insurance/src/rules.rs`
- `hr_insurance/src/setup.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr_insurance/src/claims.rs` | summary, member, enrolments_of_policy, preauth, input, ... |
| `hr_insurance/src/common.rs` | employee_id, today_date, require_self_or_staff, date_of, name, ... |
| `hr_insurance/src/enrolments.rs` | date_of_birth, enrolment, start_date, on_left, plan_of_policy, ... |
| `hr_insurance/src/migrate.rs` | slug, one, value, migrate, text, ... |
| `hr_insurance/src/payments.rs` | pay_claim, input, claim, existing, input, ... |
| `hr_insurance/src/policies.rs` | input, activate, company, start_date, create, ... |
| `hr_insurance/src/preauth.rs` | places, estimated_amount, member, provider, id, ... |
| `hr_insurance/src/premiums.rs` | month, month_bounds, month, generate, generate_current |
| `hr_insurance/src/reports.rs` | premium_utilisation, remind_pending_claims |
| `hr_insurance/src/rules.rs` | covered_on, Candidate, end, start, parse, ... |
| `hr_insurance/src/setup.rs` | code, NewProvider, name, is_network, label, ... |

## Connected Communities

- **hr/src +23 dirs** (24 cross-edges)
- **hr/src +15 dirs** (17 cross-edges)
- **hr_insurance/src · children_over_the_age_limit_are…** (4 cross-edges)
- **hr_insurance/src · d** (3 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-63")
explore(operation:"context", task:"understand hr_insurance/src · decimal_of", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
