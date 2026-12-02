---
title: Pay runs
summary: Create, calculate, approve and pay a pay run.
pages: /hr/payroll, /hr/payroll/new, /hr/payroll/{id}, /hr/payroll/{id}/request-approval
order: 0
---
# Pay runs

## 1. Create

Open **Pay runs → New pay run** and give the period. If payroll settings require it, the run must fall inside an
open payroll period.

## 2. Calculate

Click **Calculate**. The run is worked out in batches in the background; large runs take a little while. For each
person it uses:

- their salary structure and employment terms,
- the days they were employed in the period,
- leave and attendance (including overtime),
- adjustments, awards and deductions from Compensation, and staff loan repayments,
- one-off inputs you set on the run.

People whose payslip cannot be worked out are listed as **errors** with the reason. Fix the cause and click
**Recalculate**.

## 3. Approve

A run with errors cannot be approved. The person who approves must not be the person who made the run. Use
**Ask someone to approve** to send it to an approver.

Approving **locks** the period in Compensation, and tells accounting the totals. This app does not post to the
books.

## 4. Pay

Download the **Bank file** (CSV or ISO 20022) for your bank, then mark the run paid. Use **Email payslip notices**
to tell people their payslip is ready.

## Downloads

**Register (Excel)** lists every payslip line. **Correction difference (Excel)** compares a corrected run with
the original.

**Cancel run** stops a run that has not been approved.

## Who does what

| Role | Can |
|---|---|
| Payroll clerk | Create runs, set inputs, calculate, cancel |
| Payroll approver | Approve runs made by someone else |
| Payroll finance | Mark approved runs paid |
| Payroll administrator | All of the above, plus structures and assignments |

Components, structures, tax slabs, periods, banks and settings are in the **HR Configuration** app.

See also [My payslips](my_payslips.md).
