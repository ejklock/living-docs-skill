use super::*;
use crate::doc_type::spec_for_frontmatter;

fn adr() -> &'static DocTypeSpec {
    spec_for_frontmatter("ADR").expect("ADR is registered")
}

fn issue() -> &'static DocTypeSpec {
    spec_for_frontmatter("Issue").expect("Issue is registered")
}

fn facts(number: i32, status: &str, successor: Option<&str>) -> Facts {
    Facts {
        number,
        status: Some(status.to_owned()),
        successor: successor.map(str::to_owned),
    }
}

#[test]
fn a_status_may_be_set_on_a_record_with_no_successor() {
    for status in ["Proposed", "Accepted", "Deprecated"] {
        assert_eq!(refuse_set_status(adr(), &facts(1, status, None)), Ok(()));
    }
    assert_eq!(
        refuse_set_status(adr(), &facts(1, "Accepted", Some(""))),
        Ok(())
    );
}

#[test]
fn a_status_may_not_be_set_on_a_record_that_names_a_successor() {
    let refusal = refuse_set_status(adr(), &facts(1, "Accepted", Some("0002")))
        .expect_err("a named successor refuses a status");
    let text = refusal.to_string();
    assert!(
        text.contains("ADR") && text.contains("0001") && text.contains("superseded_by is 0002"),
        "{text}"
    );
    assert!(text.contains("by hand"), "{text}");
}

#[test]
fn a_status_may_not_be_set_on_a_record_whose_status_is_superseded() {
    let refusal = refuse_set_status(issue(), &facts(7, "Superseded", None))
        .expect_err("a superseded status refuses a status");
    let Refusal::StatusOnSuperseded { label, successor } = refusal;
    assert!(
        label.starts_with("Issue") && label.ends_with("0007"),
        "{label}"
    );
    assert_eq!(successor, None);
}
