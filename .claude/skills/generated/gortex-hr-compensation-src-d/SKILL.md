---
name: gortex-hr-compensation-src-d
description: "Work in the hr_compensation/src · d area — 91 symbols across 5 files (88% cohesion)"
---

# hr_compensation/src · d

91 symbols | 5 files | 88% cohesion

## When to Use

Use this skill when working on files in:
- `hr_compensation/src/adjust.rs`
- `hr_compensation/src/common.rs`
- `hr_compensation/src/gratuity.rs`
- `hr_compensation/src/rules.rs`
- `hr_compensation/src/withhold.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr_compensation/src/adjust.rs` | terms_of, Summary, employees, payroll_summary, input, ... |
| `hr_compensation/src/common.rs` | record, date_of, field |
| `hr_compensation/src/gratuity.rs` | mode, input, NewRule, min_years, make_rule, ... |
| `hr_compensation/src/rules.rs` | a_boundary_year_belongs_to_one_slab, cycles_follow_the_calendar, a_one_off_lands_in_the_period_that_holds_its_day, unpaid_days, start, ... |
| `hr_compensation/src/withhold.rs` | withheld_in, employees, start, end |

## Entry Points

- `hr_compensation/src/rules.rs::slabs_are_checked`
- `hr_compensation/src/rules.rs::a_recurring_amount_covers_every_period_it_touches`

## Connected Communities

- **hr_compensation/src · add** (7 cross-edges)
- **hr/src +15 dirs** (2 cross-edges)
- **hr/src +23 dirs** (2 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-39")
explore(operation:"context", task:"understand hr_compensation/src · d", format:"gcx")
relations(operation:"usages", target:{symbol:"hr_compensation/src/rules.rs::slabs_are_checked"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
