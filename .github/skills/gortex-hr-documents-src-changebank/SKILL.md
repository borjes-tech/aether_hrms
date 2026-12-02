---
name: gortex-hr-documents-src-changebank
description: "Work in the hr_documents/src · ChangeBank area — 81 symbols across 2 files (78% cohesion)"
---

# hr_documents/src · ChangeBank

81 symbols | 2 files | 78% cohesion

## When to Use

Use this skill when working on files in:
- `hr_documents/src/docs.rs`
- `hr_documents/src/rules.rs`

## Key Files

| File | Symbols |
|------|---------|
| `hr_documents/src/docs.rs` | input, input, change_contact, account_name, issued_on, ... |
| `hr_documents/src/rules.rs` | text, parse |

## Connected Communities

- **hr/src +15 dirs** (5 cross-edges)
- **hr_documents/src · list_for** (3 cross-edges)
- **hr_documents/src · document_ok** (3 cross-edges)
- **hr/src +23 dirs** (3 cross-edges)
- **hr_documents/src · resolve_bank_and_branch** (1 cross-edges)
- **hr_documents/src · require_bank_admin** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-43")
explore(operation:"context", task:"understand hr_documents/src · ChangeBank", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
