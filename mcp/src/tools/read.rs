//! The operations of the `read` tool: the records of the bundle, the
//! authoring guide and the import graph of a directory.

use super::{store, Answer};
use crate::args::{GuideArgs, ImportsArgs, ReadArgs, RecordsArgs};
use import_graph::AelImportGraph;
use living_docs_core::commands::effective::{self, Cites, Dependents};
use living_docs_core::commands::imports::ImportsQuery;
use living_docs_core::guide;
use living_docs_core::imports::ImportGraph;
use serde_json::Value;
use std::path::Path;

/// The refusal for parameters of a records call that exclude one another.
fn conflict_of(args: &RecordsArgs) -> Option<&'static str> {
    let depends = args.links_to.is_some() || args.impact.is_some();
    if args.cites.is_some() && (args.topic.is_some() || depends) {
        return Some("cites, topic, links_to and impact exclude one another");
    }
    let conflicts = [args.topic.is_some() && depends, args.full && args.contract];
    conflicts
        .contains(&true)
        .then_some("topic, links_to and impact exclude one another, as do full and contract")
}

/// The path of a records call's `cites`, parsed by the core.
fn cites_of(args: &RecordsArgs) -> Result<Option<Cites>, String> {
    let parsed = args.cites.as_deref().map(Cites::parse).transpose();
    parsed.map_err(|reason| format!("cites: {reason}"))
}

fn dependents_of(docs_dir: &Path, args: &RecordsArgs) -> Result<Option<Dependents>, String> {
    effective::resolve_dependents(
        &store(docs_dir),
        docs_dir,
        args.links_to.as_deref(),
        args.impact.as_deref(),
    )
}

fn rendered_guide(args: &GuideArgs) -> Result<String, String> {
    if args.list {
        if args.skill.is_some() || args.topic.is_some() {
            return Err("list excludes skill and topic".to_string());
        }
        return guide::list_json();
    }
    let skill = args.skill.as_deref().unwrap_or(guide::DEFAULT_SKILL);
    match args.topic.as_deref() {
        Some(topic) => guide::topic_json(skill, topic),
        None => guide::body_json(skill),
    }
}

fn run_guide(args: &GuideArgs) -> Answer {
    let rendered = rendered_guide(args)?;
    serde_json::from_str(&rendered).map_err(|error| error.to_string())
}

/// The import graph of a directory as the core serializes it; an empty graph
/// also carries a `note` naming the directory, where the CLI writes it to
/// standard error.
fn run_imports(docs_dir: &Path, args: &ImportsArgs) -> Answer {
    let query = ImportsQuery::new(&args.dir, args.depth)
        .map_err(|error| format!("read imports: {error}"))?;
    let root = fs_store::repository_root_or_current(docs_dir);
    if !root.join(query.directory()).is_dir() {
        let (dir, root) = (&args.dir, root.display());
        return Err(format!("DIR `{dir}` is not a directory below {root}"));
    }
    let scan = AelImportGraph.scan(&root);
    let view = query.group(&scan.files, &scan.edges);
    let mut answer = serde_json::to_value(&view).map_err(|error| error.to_string())?;
    if let (true, Value::Object(fields)) = (view.is_empty(), &mut answer) {
        let note = format!("no file the reader parses under `{}`", args.dir);
        fields.insert("note".to_string(), note.into());
    }
    Ok(answer)
}

pub(super) fn run_read(docs_dir: &Path, args: &ReadArgs) -> Answer {
    match args {
        ReadArgs::Records(args) => run_records(docs_dir, args),
        ReadArgs::Guide(args) => run_guide(args),
        ReadArgs::Imports(args) => run_imports(docs_dir, args),
    }
}

fn run_records(docs_dir: &Path, args: &RecordsArgs) -> Answer {
    if let Some(conflict) = conflict_of(args) {
        return Err(conflict.to_string());
    }
    let options = effective::Options {
        topic: args.topic.clone(),
        full: args.full,
        contract: args.contract,
        all: args.all,
        dependents: dependents_of(docs_dir, args)?,
        cites: cites_of(args)?,
    };
    let reading = effective::read(&store(docs_dir), docs_dir, &options, true);
    let mut answer: Value = serde_json::from_str(&reading.output).map_err(|e| e.to_string())?;
    if let (Some(topic), 0, Value::Object(fields)) =
        (options.topic.as_deref(), reading.matched, &mut answer)
    {
        let note = effective::empty_topic_note(reading.in_force, topic, docs_dir);
        fields.insert("in_force".to_string(), reading.in_force.into());
        fields.insert("note".to_string(), note.into());
    }
    Ok(answer)
}
