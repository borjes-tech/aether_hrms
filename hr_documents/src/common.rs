//! Helpers shared by the parts of the plugin.

pub use aether_sdk::records::{id_of, require, text, today, Record};

use aether_sdk::dates::{parse_date, NaiveDate};
use aether_sdk::prelude::*;

pub const ADMIN_ROLE: &str = "hr_documents.documents_admin";

pub fn is_admin() -> Result<bool> {
    Ok(context::current()?.has_role(ADMIN_ROLE))
}

pub fn require_admin() -> Result<()> {
    context::current()?.require_role(ADMIN_ROLE)
}

pub fn today_date() -> Result<NaiveDate> {
    parse_date(&today()?)
}

pub fn my_employee() -> Result<Option<Record>> {
    plugins::call("hr", "my_employee", &json!({}))
}


pub fn employee(id: &str) -> Result<Record> {
    let found: Option<Record> = plugins::call("hr", "get_employee", &json!({ "id": id }))?;
    found.ok_or_else(|| Error::msg(format!("there is no employee `{id}`")))
}



/// A code made from a name: letters, digits and `_` ("Human Resources" → `HUMAN_RESOURCES`). Codes are made, not typed.
pub fn code_from(name: &str) -> String {
    let mut code = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            code.push(c.to_ascii_uppercase());
        } else if !code.is_empty() && !code.ends_with('_') {
            code.push('_');
        }
    }
    code.truncate(30);
    let code = code.trim_end_matches('_');
    if code.is_empty() { "ITEM".to_string() } else { code.to_string() }
}

/// The code for a new `model` row: the one given (imports, demo data, rule packs), else one made from
/// `name`, with `_2`, `_3`… while that is taken.
pub fn new_code(model: &str, given: Option<&str>, name: &str) -> Result<String> {
    if let Some(code) = given.map(str::trim).filter(|c| !c.is_empty()) {
        return Ok(code.to_string());
    }
    let base = code_from(name);
    let mut code = base.clone();
    let mut n = 1;
    while db::count(model, aether_sdk::db::Filter::eq("code", code.as_str()))? > 0 {
        n += 1;
        code = format!("{base}_{n}");
    }
    Ok(code)
}
