---
title: Employees
summary: Find people, read their record, and change their employment terms.
pages: /hr/employees, /hr/employees/{id}
order: 10
---
# Employees

The **Employees** list shows everyone in your organisation. Search by name or number, or filter by department and
status. Click a person to open their record.

## How people are added

There is no "New employee" form. A person becomes an employee in one of two ways:

- **Enrollment**: HR invites the new hire, they fill in their own details, HR approves and the employee is
  created. This needs the Employee Enrollment app.
- **Accepted offer**: a candidate in Recruitment accepts an offer and is hired.

Both paths run the same checks. A **hire hold** placed by another app (for example an onboarding step that must be
done first) stops the hire until it is released.

Each new employee gets a number from the employee number rules set up in HR Configuration. Without a rule the
number looks like `EMP-00042`.

## The employee record

The record is split into tabs. Other HR apps add their own tabs (leave balance, documents, insurance, …).

- **Employment history** holds the person's terms (job, department, manager, wage, working calendar, contract)
  as **dated rows**. A change is a new row from a date, not an overwrite, so you can always see what applied when.
  A row dated in the future becomes current on its date, overnight.
- **Private details** (home address, birth date, identity numbers, …) are kept apart and are visible only to the
  roles allowed to see them.
- **Dependents** and **skills** are lists on the person.

## Status

A person's status (for example active, on notice, left) changes only along allowed steps. Leaving and rehiring
are recorded, so the history stays complete.
