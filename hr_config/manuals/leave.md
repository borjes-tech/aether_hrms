---
title: Leave setup
summary: Leave types, leave periods and department approvers.
pages: /hr/config/leave-types, /hr/config/leave-types/new, /hr/config/leave-types/{id}, /hr/config/leave/periods, /hr/config/leave/periods/new, /hr/config/leave/approvers, /hr/config/leave/approvers/new
order: 20
---
# Leave setup

## Leave types

Each leave type has its own rules:

- **Approval**: none, manager, HR, or both.
- **Notice**: how many days ahead it must be asked for.
- **Half days** allowed or not.
- **Sandwich**: whether weekends and holidays between leave days count.
- **Negative balance**: whether a balance may go below zero.
- **Earned / yearly** grants, and **carry-forward** into the next year with its limit and expiry.

A request copies the type's rules when it is sent, so editing a type does not change requests already in flight.

## Leave periods

A **leave period** names a range of dates (for example "2027") so days can be granted to a list of people, a
department or everyone at once. Granting again for the same period does not grant twice.

## Leave approvers

A **department approver** decides leave for people with no manager. The nearest department above that has an
approver is used; if none has one, HR decides.
