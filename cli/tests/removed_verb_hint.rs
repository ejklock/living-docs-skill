use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_living-docs"))
        .args(args)
        .output()
        .unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn removed_verb_set_names_the_grouped_command_with_the_remaining_arguments() {
    let out = run(&["set", "issue/0001", "status", "closed"]);
    assert_eq!(out.status.code(), Some(2));
    let err = stderr(&out);
    assert!(
        err.contains("living-docs write set issue/0001 status closed"),
        "stderr: {err}"
    );
}

#[test]
fn removed_verb_maps_each_old_name_to_its_grouped_form() {
    let cases: [(&[&str], &str); 8] = [
        (&["new", "adr", "Title"], "living-docs write new adr Title"),
        (&["guide", "adr"], "living-docs read guide adr"),
        (&["index"], "living-docs manage index"),
        (&["fmt"], "living-docs manage fmt"),
        (&["install", "hooks"], "living-docs manage install hooks"),
        (
            &["uninstall", "hooks"],
            "living-docs manage uninstall hooks",
        ),
        (
            &["completions", "bash"],
            "living-docs manage completions bash",
        ),
        (
            &["--docs-dir", "d", "index"],
            "living-docs --docs-dir d manage index",
        ),
    ];
    for (args, expected) in cases {
        let out = run(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        let err = stderr(&out);
        assert!(err.contains(expected), "{args:?} stderr: {err}");
    }
}

#[test]
fn removed_verb_supersede_names_the_deprecation_through_write_set() {
    let out = run(&["supersede", "adr/0001", "adr/0002"]);
    assert_eq!(out.status.code(), Some(2));
    let err = stderr(&out);
    assert!(
        err.contains("living-docs write set adr/0001 status Deprecated"),
        "stderr: {err}"
    );
}

#[test]
fn removed_verb_supersede_without_a_reference_uses_a_placeholder() {
    let bare = stderr(&run(&["supersede"]));
    assert!(
        bare.contains("living-docs write set <ref> status Deprecated"),
        "stderr: {bare}"
    );
    let flagged = stderr(&run(&["supersede", "--dry-run", "adr/1", "adr/2"]));
    assert!(
        flagged.contains("living-docs write set adr/1 status Deprecated"),
        "stderr: {flagged}"
    );
}

#[test]
fn removed_verb_quotes_an_argument_that_needs_it() {
    let err = stderr(&run(&["set", "issue/0001", "title", "a b"]));
    assert!(err.contains("'a b'"), "stderr: {err}");
}

#[test]
fn removed_verb_unknown_name_keeps_clap_message_without_a_hint() {
    let out = run(&["frobnicate"]);
    assert_eq!(out.status.code(), Some(2));
    let err = stderr(&out);
    assert!(err.contains("unrecognized subcommand"), "stderr: {err}");
    assert!(!err.contains("hint:"), "stderr: {err}");
}

#[test]
fn removed_verb_json_mode_keeps_stdout_empty_and_the_exit_code() {
    let out = run(&["--json", "set", "issue/0001", "status", "closed"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
}
