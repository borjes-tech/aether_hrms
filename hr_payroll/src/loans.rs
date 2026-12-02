//! Staff loan repayments taken through payroll. A structure that declares the input `loan_deduction` gets what
//! hr_loan plans for the person in the batch; the split by loan is kept on the payslip (`inputs.loan_lines`) and
//! reported to hr_loan once, when the run is approved. hr_loan is optional: without it the input is zero.

use std::collections::BTreeMap;

use aether_sdk::dates::{format_date, NaiveDate};
use aether_sdk::db::Filter;
use aether_sdk::decimal::Decimal;
use aether_sdk::prelude::*;

use crate::common::{int, text, Record};

/// What one person repays in this run: the total, and the split by loan (`[{ loan, amount }]`).
pub struct Planned {
    pub total: String,
    pub lines: Value,
}

/// Each person's repayment for a batch, through the run's last day.
pub fn planned(run: &Record, ids: &[String], snapshot: &Value, end: NaiveDate) -> Result<BTreeMap<String, Planned>> {
    // A correction run takes what the corrected run took: that was reported already, and planning again would
    // find it paid and make the difference refund it.
    if let Some(original) = text(run, "correction_of") {
        return taken_by(original, ids);
    }
    // shortcut: the pay a loan may take a share of is the wage in the employment terms, not the net after other
    // deductions (and an hourly wage caps low, so repayments defer rather than over-deduct); plan after the
    // calculation instead if caps need to follow the real net.
    let items: Vec<Value> = ids
        .iter()
        .filter_map(|id| snapshot[id.as_str()]["terms"]["wage"].as_str().map(|wage| json!({ "employee": id, "available": wage })))
        .collect();
    if items.is_empty() {
        return Ok(BTreeMap::new());
    }
    let plan: Value = plugins::call("hr_loan", "payroll_loan_plan", &json!({ "items": items, "through": format_date(end) }))?;
    let mut out = BTreeMap::new();
    for person in plan["employees"].as_array().into_iter().flatten() {
        let Some(id) = person["employee"].as_str() else { continue };
        let mut lines = Vec::new();
        for line in person["loans"].as_array().into_iter().flatten() {
            let amount = Decimal::parse(line["deduct"].as_str().unwrap_or("0"))?;
            if !amount.is_zero() {
                lines.push(json!({ "loan": line["loan"], "amount": amount }));
            }
        }
        if !lines.is_empty() {
            out.insert(id.to_string(), Planned { total: person["deduct"].as_str().unwrap_or("0").to_string(), lines: Value::Array(lines) });
        }
    }
    Ok(out)
}

/// What the latest attempt of an earlier run deducted, per person. Its lines are not reported again.
fn taken_by(run_id: &str, ids: &[String]) -> Result<BTreeMap<String, Planned>> {
    let Some(run) = db::get::<Record>("pay_run", run_id)? else { return Ok(BTreeMap::new()) };
    let filter = Filter::eq("run", run_id).and(Filter::eq("attempt", int(&run, "attempt"))).and(Filter::one_of("employee", ids.to_vec()));
    let mut out = BTreeMap::new();
    for slip in db::find::<Record>("payslip").matching(filter).limit(1000).all()? {
        let total = &slip["inputs"]["loan_deduction"];
        if let (Some(id), false) = (text(&slip, "employee"), total.is_null()) {
            let total = total.as_str().map(str::to_string).unwrap_or_else(|| total.to_string());
            out.insert(id.to_string(), Planned { total, lines: json!([]) });
        }
    }
    Ok(out)
}

/// Tell hr_loan what this run took, by loan. Safe to repeat: hr_loan books each run and loan once.
pub fn report(run_id: &str, run: &Record) -> Result<()> {
    let filter = Filter::eq("run", run_id).and(Filter::eq("attempt", int(run, "attempt")));
    let mut items: Vec<Value> = Vec::new();
    let mut offset = 0;
    loop {
        let page: Vec<Record> = db::find("payslip").matching(filter.clone()).order_by("employee").limit(1000).offset(offset).all()?;
        for slip in &page {
            items.extend(slip["inputs"]["loan_lines"].as_array().into_iter().flatten().cloned());
        }
        if page.len() < 1000 {
            break;
        }
        offset += 1000;
    }
    if !items.is_empty() {
        plugins::call::<Value>("hr_loan", "payroll_loan_report", &json!({ "run": run_id, "items": items }))?;
    }
    Ok(())
}
