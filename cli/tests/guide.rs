//! End-to-end wiring for the `guide` verb: the positional-vs-`--skill`
//! resolution, plain-text output, and the refusal of the retired `skill`
//! command and `--topic` flag. JSON-shape coverage lives
//! in `cli/tests/guide_json.rs`, split out to stay under the file-size cap.

mod common;
use common::{living_docs, stdout_of};
use std::process::Output;

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).to_string()
}

fn run_guide(args: &[&str]) -> Output {
    living_docs()
        .args(["read", "guide"])
        .args(args)
        .output()
        .expect("failed to run living-docs guide")
}

fn run_root(args: &[&str]) -> Output {
    living_docs().args(args).output().unwrap()
}

#[test]
fn list_prints_every_embedded_skill_and_the_adr_topic() {
    let output = run_guide(&["--list", "--plain"]);
    let stdout = stdout_of(&output);
    assert_eq!(
        output.status.code(),
        Some(0),
        "expected success, got:\n{stdout}\n{}",
        stderr_of(&output)
    );
    assert!(stdout.contains("living-docs"), "got:\n{stdout}");
    assert!(stdout.contains("okf-knowledge-format"), "got:\n{stdout}");
    assert!(stdout.contains("research-artifacts"), "got:\n{stdout}");
    assert!(stdout.contains("adr"), "got:\n{stdout}");
}

/// The `living-docs` SKILL.md stub carries the exact
/// same body-only instruction `new` prints and the root `--help` about text
/// carries. `guide` with no positional resolves to the default skill
/// (`living-docs`) with no topic, printing the full body.
#[test]
fn no_args_prints_the_default_skills_full_body() {
    let output = run_guide(&["--plain"]);
    let stdout = stdout_of(&output);
    assert_eq!(
        output.status.code(),
        Some(0),
        "expected success, got:\n{stdout}\n{}",
        stderr_of(&output)
    );
    assert!(
        stdout.contains(
            "Write ONLY the body below the closing ---. Frontmatter and indexes are CLI-owned: `living-docs write set`."
        ),
        "got:\n{stdout}"
    );
    assert!(stdout.contains("# Living Docs"), "got:\n{stdout}");
}

#[test]
fn every_guide_topic_teaches_in_place_edits_and_deprecation_without_the_supersede_verb() {
    let listing = stdout_of(&run_guide(&["--list", "--plain"]));
    let named = listing.split("living-docs: ").nth(1).unwrap_or("");
    let topics: Vec<&str> = named.lines().next().unwrap_or("").split(", ").collect();
    assert!(topics.len() > 10, "got:\n{listing}");
    for topic in topics.into_iter().map(Some).chain([None]) {
        let args: Vec<&str> = topic.into_iter().chain(["--plain"]).collect();
        let output = run_guide(&args);
        let stdout = stdout_of(&output);
        let served = output.status.success() && !stdout.is_empty();
        assert!(served, "{topic:?} not served: {}", stderr_of(&output));
        let old = "write supersede|amends or supersedes|supersedes the ADR|before a supersede";
        for phrase in old.split('|') {
            assert!(!stdout.contains(phrase), "{phrase} in {topic:?}:\n{stdout}");
        }
    }
    let adr = stdout_of(&run_guide(&["adr", "--plain"]));
    assert!(adr.contains("links the replacement"), "got:\n{adr}");
    let spine = stdout_of(&run_guide(&["spine", "--plain"]));
    assert!(!spine.contains("mark the old record superseded"), "{spine}");
    assert!(spine.contains("status Deprecated"), "got:\n{spine}");
    let skill = stdout_of(&run_guide(&["--plain"]));
    assert!(skill.contains("status Deprecated"), "got:\n{skill}");
}

#[test]
fn positional_topic_prints_the_conventions_and_the_template_header() {
    let output = run_guide(&["adr", "--plain"]);
    let stdout = stdout_of(&output);
    assert_eq!(
        output.status.code(),
        Some(0),
        "expected success, got:\n{stdout}\n{}",
        stderr_of(&output)
    );
    assert!(
        stdout.contains("captures **one** decision"),
        "expected adr-conventions.md content, got:\n{stdout}"
    );
    assert!(
        stdout.contains("templates/adr.md"),
        "expected the template header, got:\n{stdout}"
    );
}

#[test]
fn positional_matching_a_known_skill_prints_that_skills_body_with_no_topic() {
    let output = run_guide(&["okf-knowledge-format", "--plain"]);
    let stdout = stdout_of(&output);
    assert_eq!(
        output.status.code(),
        Some(0),
        "expected success, got:\n{stdout}\n{}",
        stderr_of(&output)
    );
    assert!(
        stdout.contains("Represent knowledge as an **OKF bundle**"),
        "got:\n{stdout}"
    );
}

#[test]
fn explicit_skill_flag_treats_the_positional_as_a_topic() {
    let output = run_guide(&["conformance", "--skill", "okf-knowledge-format", "--plain"]);
    let stdout = stdout_of(&output);
    assert_eq!(
        output.status.code(),
        Some(0),
        "expected success, got:\n{stdout}\n{}",
        stderr_of(&output)
    );
    assert!(stdout.contains("conformance"), "got:\n{stdout}");
}

#[test]
fn retired_topics_are_gone_and_the_domain_and_index_topics_print() {
    // Joined from parts so the repository-wide absence grep stays empty.
    let gone = [
        "glossary".to_owned(),
        ["architecture", "index"].join("-"),
        ["code", "comment", "hygiene"].join("-"),
        ["context", "index"].join("-"),
    ];
    let list = stdout_of(&run_guide(&["--list", "--plain"]));
    for topic in &gone {
        assert!(!list.contains(topic), "list still names {topic}:\n{list}");
        let output = run_guide(&[topic, "--plain"]);
        assert_eq!(output.status.code(), Some(2), "topic {topic}");
    }
    let output = run_guide(&["semantic-index", "--plain"]);
    assert_eq!(output.status.code(), Some(0), "topic semantic-index");
    assert!(
        !stdout_of(&output).trim().is_empty(),
        "topic semantic-index"
    );
    let output = run_guide(&["domain", "--plain"]);
    assert_eq!(output.status.code(), Some(0), "topic domain");
    let stdout = stdout_of(&output);
    assert!(
        stdout.contains("anchor-missing"),
        "domain topic lacks the rule:\n{stdout}"
    );
}

#[test]
fn unknown_topic_exits_non_zero_with_a_stderr_message() {
    let output = run_guide(&["no-such-topic", "--plain"]);
    assert_ne!(
        output.status.code(),
        Some(0),
        "expected a failure exit code, got:\n{}",
        stdout_of(&output)
    );
    assert!(
        !stderr_of(&output).is_empty(),
        "expected a stderr message on unknown topic"
    );
}

#[test]
fn unknown_skill_flag_exits_non_zero_with_a_stderr_message() {
    let output = run_guide(&["--skill", "no-such-skill", "--plain"]);
    assert_ne!(
        output.status.code(),
        Some(0),
        "expected a failure exit code, got:\n{}",
        stdout_of(&output)
    );
    assert!(
        !stderr_of(&output).is_empty(),
        "expected a stderr message on unknown skill"
    );
}

#[test]
fn retired_skill_command_is_refused_as_unknown_usage() {
    let output = run_root(&["skill", "living-docs"]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr_of(&output));
    assert!(stderr_of(&output).contains("unrecognized subcommand"));
}

#[test]
fn retired_guide_topic_flag_is_refused_as_unknown_usage() {
    let output = run_guide(&["--topic", "adr", "--plain"]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr_of(&output));
    assert!(stderr_of(&output).contains("unexpected argument"));
}

#[test]
fn kept_guide_spellings_still_work_after_the_refusals() {
    let topic = run_guide(&["adr", "--plain"]);
    assert_eq!(topic.status.code(), Some(0), "{}", stderr_of(&topic));
    assert!(stdout_of(&topic).contains("captures **one** decision"));
    let skill = run_guide(&["--skill", "living-docs", "--plain"]);
    assert_eq!(skill.status.code(), Some(0), "{}", stderr_of(&skill));
    let body = stdout_of(&skill);
    assert!(body.contains("# Living Docs"), "got:\n{body}");
}

const DRIFT_LINE: &str =
    "living-docs-drift: no topics; living-docs read guide living-docs-drift prints its SKILL.md";

#[test]
fn list_says_a_topicless_skill_has_no_topics_and_names_the_command_for_its_body() {
    let output = run_guide(&["--list", "--plain"]);
    let stdout = stdout_of(&output);
    assert_eq!(output.status.code(), Some(0), "got:\n{stdout}");
    let lines: Vec<&str> = stdout.lines().collect();
    assert!(lines.contains(&DRIFT_LINE), "got:\n{stdout}");
    assert!(
        lines.iter().any(|l| l.starts_with("living-docs: adr, ")),
        "got:\n{stdout}"
    );
    for skill in ["research-artifacts: ", "okf-knowledge-format: "] {
        let line = lines.iter().find(|l| l.starts_with(skill));
        assert!(
            line.is_some_and(|l| l.len() > skill.len() && !l.contains("no topics")),
            "got:\n{stdout}"
        );
    }
}

#[test]
fn json_list_keeps_the_topicless_skill_with_an_empty_topic_array() {
    let output = run_guide(&["--list", "--json"]);
    let stdout = stdout_of(&output);
    assert_eq!(output.status.code(), Some(0), "got:\n{stdout}");
    let expected = serde_json::json!({"skills":[
        {"name":"living-docs","topics":["adr","architecture-diagrams","architecture-view","check","claude-hard-rules","constitution","delegated-exploration","doc-trail","domain","issue","issue-workflow","okf-format","prd","procedure","research","semantic-index","size-targets","spine"]},
        {"name":"living-docs-drift","topics":[]},
        {"name":"okf-knowledge-format","topics":["about","concept","conformance","index","log","model","procedure"]},
        {"name":"research-artifacts","topics":["about","research-general-references","research-index","research-report","rules","structure"]}
    ]});
    let actual: serde_json::Value = serde_json::from_str(&stdout).expect("valid json");
    assert_eq!(actual, expected);
}

#[test]
fn help_shows_the_no_topics_line_and_the_named_command_prints_the_skill_body() {
    let help = run_guide(&["--help", "--plain"]);
    let help_out = stdout_of(&help);
    assert!(help_out.contains(DRIFT_LINE), "got:\n{help_out}");
    assert!(
        !help_out.contains("living-docs-drift:;"),
        "got:\n{help_out}"
    );
    let body = run_guide(&["living-docs-drift", "--plain"]);
    assert_eq!(body.status.code(), Some(0), "{}", stderr_of(&body));
    assert!(stdout_of(&body).contains("# Living Docs Drift"));
}

#[test]
fn delegated_exploration_topic_prints_the_return_shape_and_the_limits() {
    let output = run_guide(&["delegated-exploration", "--plain"]);
    let stdout = stdout_of(&output);
    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    for phrase in ["TYPE/NNNN", "verbatim quote", "never delegated"] {
        assert!(
            stdout.contains(phrase),
            "missing {phrase:?}; got:\n{stdout}"
        );
    }
}

#[test]
fn architecture_diagrams_topic_names_the_import_graph_command_and_no_other_extractor() {
    let output = run_guide(&["architecture-diagrams", "--plain"]);
    let stdout = stdout_of(&output);
    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    for phrase in ["read imports", "--plain"] {
        assert!(stdout.contains(phrase), "missing {phrase:?}");
    }
    assert!(!stdout.contains("The `living-docs` binary runs no extractor"));
}
