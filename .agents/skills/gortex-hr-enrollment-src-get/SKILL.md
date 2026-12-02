---
name: gortex-hr-enrollment-src-get
description: "Work in the hr_enrollment/src · get area — 138 symbols across 7 files (79% cohesion)"
---

# hr_enrollment/src · get

138 symbols | 7 files | 79% cohesion

## When to Use

Use this skill when working on files in:
- `hr_enrollment/src/common.rs`
- `hr_enrollment/src/custom.rs`
- `hr_enrollment/src/enrollment.rs`
- `hr_enrollment/src/policy.rs`
- `hr_enrollment/src/portal.rs`
- `hr_enrollment/src/rules.rs`
- `hr_enrollment/src/token.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr_enrollment/src/common.rs` | days, result, now_text, T, require_hr, ... |
| `hr_enrollment/src/custom.rs` | answers, Answers, input, token, row, ... |
| `hr_enrollment/src/enrollment.rs` | start, shown, input, clean, issue, ... |
| `hr_enrollment/src/policy.rs` | trimmed, update, input, create, data, ... |
| `hr_enrollment/src/portal.rs` | input, token, minimum_age_of, secret, finish, ... |
| `hr_enrollment/src/rules.rs` | email, names, can_move, input, choices, ... |
| `hr_enrollment/src/token.rs` | token, hash, hash_ignores_surrounding_space |

## Connected Communities

- **hr/src +23 dirs** (12 cross-edges)
- **hr_enrollment/src · check_submission** (4 cross-edges)
- **hr_enrollment/src · sha256_hex** (2 cross-edges)
- **hr_enrollment/src · birth_window** (1 cross-edges)
- **hr_enrollment/src · bad_answers_are_named** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-49")
explore(operation:"context", task:"understand hr_enrollment/src · get", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
