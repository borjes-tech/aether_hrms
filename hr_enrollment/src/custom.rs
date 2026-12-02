//! Custom fields: questions HR adds to the enrollment form on top of the fixed sections (a degree, a T-shirt
//! size). The new hire answers them on a second step after the main form; the answers stay on the enrollment
//! (section `custom`), because the employee record has no place for fields HR made up.

use aether_sdk::prelude::*;

use crate::common::{id_of, pick, require_hr, text, Empty, Id, Record};
use crate::{portal, rules};

const FIELDS: &[&str] = &["label", "kind", "options", "help", "required", "position", "is_active"];

#[derive(Deserialize)]
struct Change {
    id: String,
    #[serde(flatten)]
    fields: Record,
}

#[derive(Deserialize)]
struct Token {
    token: String,
}

#[derive(Deserialize)]
struct Answers {
    token: String,
    #[serde(default)]
    answers: Record,
}

/// The fields as HR typed them, trimmed and checked. `whole` is true on create, when label and kind must be there.
fn checked(input: &Record, whole: bool) -> Result<Record> {
    let mut data = pick(input, FIELDS);
    for field in ["label", "options", "help"] {
        if let Some(value) = text(&data, field).map(str::trim).map(str::to_string) {
            data[field] = json!(value);
        }
    }
    if let Some(position) = text(&data, "position").and_then(|s| s.trim().parse::<i64>().ok()) {
        data["position"] = json!(position);
    }
    if (whole || data.get("label").is_some()) && text(&data, "label").is_none_or(str::is_empty) {
        return Err(Error::msg("give the field a question"));
    }
    if whole && data.get("kind").is_none() {
        data["kind"] = json!("text");
    }
    if let Some(kind) = data.get("kind") {
        if !kind.as_str().is_some_and(|k| rules::ANSWER_KINDS.contains(&k)) {
            return Err(Error::msg(format!("the answer type must be one of: {}", rules::ANSWER_KINDS.join(", "))));
        }
    }
    Ok(data)
}

/// A choice, dropdown or multi field needs choices to pick from.
fn check_choices(row: &Record) -> Result<()> {
    let kind = text(row, "kind").unwrap_or("text");
    if ["choice", "dropdown", "multi"].contains(&kind) && rules::choices(text(row, "options")).is_empty() {
        return Err(Error::msg("list the choices, separated by commas"));
    }
    Ok(())
}

fn create(input: Record) -> Result<Record> {
    require_hr()?;
    let data = checked(&input, true)?;
    check_choices(&data)?;
    db::create("enr_field", &data)
}

fn update(input: Change) -> Result<Record> {
    require_hr()?;
    let data = checked(&input.fields, false)?;
    let mut merged = db::get::<Record>("enr_field", &input.id)?.ok_or_else(|| Error::msg("there is no such field"))?;
    if let (Some(merged), Some(data)) = (merged.as_object_mut(), data.as_object()) {
        merged.extend(data.clone());
    }
    check_choices(&merged)?;
    db::update("enr_field", &input.id, &data)?.ok_or_else(|| Error::msg("there is no such field"))
}

/// The fields new hires are asked now, in order.
pub(crate) fn asked() -> Result<Vec<Record>> {
    db::find("enr_field").filter("is_active", true).order_by("position").limit(100).all()
}

/// The fields as the questions `<questionnaire>` draws, with the id it sends answers back under.
fn as_questions(fields: &[Record]) -> Result<Vec<Record>> {
    fields
        .iter()
        .map(|f| {
            Ok(json!({
                "id": id_of(f)?,
                "label": text(f, "label").unwrap_or(""),
                "kind": text(f, "kind").unwrap_or("text"),
                "required": f.get("required").and_then(Value::as_bool).unwrap_or(false),
                "help": text(f, "help").unwrap_or(""),
                "options": rules::choices(text(f, "options")),
            }))
        })
        .collect()
}

/// The enrollment behind a link, while its main form is filled in and it is still open to answer.
fn open_for_answers(token: &str) -> Result<std::result::Result<Record, &'static str>> {
    let row = portal::by_token(token)?;
    if !rules::OPEN_FOR_HIRE.contains(&text(&row, "status").unwrap_or("")) {
        return Ok(Err("You have already sent your details. HR will be in touch."));
    }
    let id = id_of(&row)?;
    let filled: Option<Record> = db::find("enrollment_section").filter("enrollment", id).filter("kind", "personal").first()?;
    if filled.is_none() {
        return Ok(Err("Fill in and submit the main form first, then answer these questions."));
    }
    Ok(Ok(row))
}

fn questions(input: Token) -> Result<Record> {
    let row = match open_for_answers(&input.token)? {
        Ok(row) => row,
        Err(locked) => return Ok(json!({ "questions": [], "locked": locked })),
    };
    let note = text(&row, "review_note").map(|n| format!("\n\nNote from HR: {n}")).unwrap_or_default();
    Ok(json!({
        "intro": format!("A few more questions from HR. Your details are sent once you answer them.{note}"),
        "questions": as_questions(&asked()?)?,
    }))
}

fn answer(input: Answers) -> Result<Record> {
    let row = match open_for_answers(&input.token)? {
        Ok(row) => row,
        Err(locked) => return Err(Error::msg(locked)),
    };
    let id = id_of(&row)?.to_string();
    // The questionnaire answers under each field's id, which is what `check_answers` reads.
    let kept = rules::check_answers(&asked()?, &input.answers).map_err(Error::msg)?;
    let data = json!({ "answers": kept });
    let existing: Option<Record> = db::find("enrollment_section").filter("enrollment", id.as_str()).filter("kind", "custom").first()?;
    match existing {
        Some(section) => {
            db::update::<Record>("enrollment_section", id_of(&section)?, &json!({ "data": data, "status": "submitted", "comment": null }))?;
        }
        None => {
            db::create::<Record>("enrollment_section", &json!({ "enrollment": id, "kind": "custom", "data": data, "status": "submitted" }))?;
        }
    }
    portal::finish(&id)?;
    Ok(json!({ "thanks": "Thank you. HR will review your details." }))
}

/// The answers of one enrollment as lines HR reads: `Question: answer`.
pub(crate) fn answers_text(data: Option<&Value>) -> String {
    data.and_then(|d| d.get("answers"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|a| format!("{}: {}", text(a, "label").unwrap_or(""), text(a, "answer").unwrap_or("")))
        .collect::<Vec<_>>()
        .join("\n")
}

handler! {
    fn list_enrollment_fields(_: Empty) -> Vec<Record> {
        require_hr()?;
        db::find("enr_field").order_by("position").limit(200).all()
    }

    fn get_enrollment_field(input: Id) -> Option<Record> {
        require_hr()?;
        db::get("enr_field", &input.id)
    }

    fn create_enrollment_field(input: Record) -> Record {
        create(input)
    }

    fn update_enrollment_field(input: Change) -> Record {
        update(input)
    }

    /// Answers already given keep their own copy of the question, so deleting a field loses nothing HR has.
    fn delete_enrollment_field(input: Id) -> Record {
        require_hr()?;
        let row = db::get::<Record>("enr_field", &input.id)?.ok_or_else(|| Error::msg("there is no such field"))?;
        db::delete::<Record>("enr_field", id_of(&row)?)?;
        Ok(json!({ "ok": true }))
    }

    /// The custom questions for the person holding this enrollment link.
    fn enroll_questions(input: Token) -> Record {
        questions(input)
    }

    fn enroll_answer(input: Answers) -> Record {
        answer(input)
    }
}
