---
title: Organisation setup
summary: Work locations, cost centres and employee number rules.
pages: /hr/config/locations, /hr/config/locations/new, /hr/config/locations/{id}, /hr/config/cost-centres, /hr/config/cost-centres/new, /hr/config/cost-centres/{id}, /hr/config/numbering, /hr/config/numbering/new, /hr/config/numbering/{id}
order: 10
---
# Organisation setup

## Work locations

A **work location** is a site or branch, with its address and time zone. People and departments name one.

## Cost centres

**Cost centres** are picked on people and departments so costs can be reported by them.

## Employee numbers

A rule makes the number given to each new hire, from a pattern such as `EMP-{number:5}` or
`{department_code}-{year}-{number:4}`:

| Placeholder | Becomes |
|---|---|
| `{number:N}` | The next number of the series, padded to N digits |
| `{year}` | The year of the hire |
| `{department_code}` | The code of the hire's department |

A rule can apply to one department or one employment type. The **most specific** active rule wins; without any,
numbers look like `EMP-00001`. Preview a rule before saving it.
