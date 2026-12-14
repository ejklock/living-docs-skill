use crate::args::{
    CheckArgs, FmtArgs, GuideArgs, IndexArgs, ManageArgs, ManageCall, NewArgs, ReadArgs, ReadCall,
    RecordsArgs, SetArgs, ViewArgs, WriteArgs, WriteCall,
};
use crate::{export_view, BundleServer};
use fs_store::{git, FsStore};
use living_docs_core::check;
use living_docs_core::commands::effective::{self, Cites, Dependents};
use living_docs_core::commands::fmt::{self, Outcome as FmtOutcome, Seeds};
use living_docs_core::commands::index::Indexed;
use living_docs_core::commands::{index, missing_bundle, new, set, splice};
use living_docs_core::guide;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::{tool, tool_router};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

type Answer = Result<Value, String>;
type Written = Result<Value, Refusal>;

fn store(docs_dir: &Path) -> FsStore {
    FsStore::rooted(docs_dir)
}

fn shown(path: &Path) -> String {
    path.display().to_string()
}

fn shown_all(paths: &[PathBuf]) -> Vec<String> {
    paths.iter().map(|path| shown(path)).collect()
}

/// Why a call is an error result: a plain message, or a write that landed but
/// whose index refresh failed, so the result still names what was written.
pub(crate) enum Refusal {
    Message(String),
    Written(Value),
}

impl From<String> for Refusal {
    fn from(message: String) -> Self {
        Self::Message(message)
    }
}

/// Adds the written indexes to a write's result, as the CLI prints them; when
/// the refresh failed the result also carries the failures and becomes an error.
fn indexed(mut written: Value, done: &Indexed) -> Result<Value, Refusal> {
    written["indexed"] = json!(shown_all(&done.written));
    if done.failures.is_empty() {
        return Ok(written);
    }
    let failures: Vec<String> = done.failures.iter().map(ToString::to_string).collect();
    written["failures"] = json!(failures);
    Err(Refusal::Written(written))
}

fn run_new(docs_dir: &Path, args: &NewArgs) -> Written {
    let seeded = git::seeded_owner(docs_dir, &args.doc_type, args.owner.as_deref());
    let opts = new::NewOptions {
        description: args.description.as_deref(),
        kind: args.kind.as_deref(),
        owner: args.owner.as_deref().or(seeded.as_deref()),
        body: args.body.as_deref(),
        dir: args.dir.as_deref(),
    };
    let store = store(docs_dir);
    let query = effective::Query::new(&args.title, opts.description, opts.body);
    let asked = effective::adr_asked(&store, docs_dir, &args.doc_type, &query);
    let created = new::write(&store, docs_dir, &args.doc_type, &args.title, &opts)?;
    let written = json!({
        "path": shown(&created.path),
        "instruction": new::BODY_ONLY_INSTRUCTION,
    });
    with_ask(indexed(written, &created.indexed), asked)
}

/// Appends an ADR's `in_force`, `ask` and, when any, `candidates` after the
/// written fields, on success and on the refusal that names what was written.
fn with_ask(result: Written, asked: Option<effective::Asked>) -> Written {
    let Some(asked) = asked else { return result };
    let add = |mut value: Value| {
        value["in_force"] = json!(asked.in_force);
        value["ask"] = json!(effective::adr_ask());
        if !asked.candidates.is_empty() {
            value["candidates"] = json!(asked.candidates);
        }
        value
    };
    match result {
        Ok(value) => Ok(add(value)),
        Err(Refusal::Written(value)) => Err(Refusal::Written(add(value))),
        Err(other) => Err(other),
    }
}

fn run_set(docs_dir: &Path, args: &SetArgs) -> Written {
    let store = store(docs_dir);
    let reference = args.reference.as_str();
    let (key, value, applied) = match (&args.key, &args.value, &args.heading, &args.text) {
        (Some(key), Some(value), None, None) => {
            let applied = set::apply(&store, docs_dir, reference, key, value)?;
            (key.as_str(), value.as_str(), applied)
        }
        (None, None, Some(heading), Some(text)) => {
            let applied = set::apply_section(&store, docs_dir, reference, heading, text)?;
            ("section", heading.as_str(), applied)
        }
        _ => {
            return Err("set takes `key` and `value`, or `heading` and `text`"
                .to_string()
                .into())
        }
    };
    let written = json!({
        "path": shown(&applied.path),
        "key": key,
        "value": value,
        "rewritten": shown_all(&applied.rewritten),
        "changed": applied.changed,
    });
    indexed(written, &applied.indexed)
}

fn run_write(docs_dir: &Path, args: &WriteArgs) -> Written {
    match args {
        WriteArgs::New(args) => run_new(docs_dir, args),
        WriteArgs::Set(args) => run_set(docs_dir, args),
    }
}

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

fn run_read(docs_dir: &Path, args: &ReadArgs) -> Answer {
    let args = match args {
        ReadArgs::Records(args) => args,
        ReadArgs::Guide(args) => return run_guide(args),
    };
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

fn run_view(docs_dir: &Path, args: &ViewArgs) -> Written {
    let request = splice::Request {
        view: &args.view,
        inputs: &args.inputs,
        command: args.command.as_deref(),
        mermaid: &args.mermaid,
    };
    let done = splice::apply(&store(docs_dir), docs_dir, &request)?;
    let written = json!({
        "path": shown(&done.path),
        "created": done.created,
        "warnings": done.warnings,
    });
    indexed(written, &done.indexed)
}

fn run_index(docs_dir: &Path, args: &IndexArgs) -> Written {
    let written = index::write(&store(docs_dir), docs_dir, args.doc_type.clone())?;
    Ok(json!({ "files": shown_all(&written) }))
}

fn run_fmt(docs_dir: &Path, args: &FmtArgs) -> Written {
    let seeds = Seeds {
        owner: git::identity(docs_dir),
        added_at: Some(git::added_at),
    };
    missing_bundle::require_dir_for_tool(docs_dir)?;
    let outcome = fmt::outcome_for_bundle(&store(docs_dir), docs_dir, args.check_only, &seeds)?;
    Ok(match outcome {
        FmtOutcome::Rewritten(paths) => json!({ "files": shown_all(&paths) }),
        FmtOutcome::Pending(paths) => json!({ "pending": shown_all(&paths) }),
    })
}

fn run_check(docs_dir: &Path, args: &CheckArgs) -> Answer {
    let report = check::compile(&store(docs_dir), docs_dir, args.require_owner)
        .ok_or_else(|| missing_bundle::for_tool(docs_dir))?;
    serde_json::to_value(&report).map_err(|error| error.to_string())
}

pub(crate) fn shaped<E: Into<Refusal>>(answer: Result<Value, E>) -> CallToolResult {
    match answer.map_err(Into::into) {
        Ok(data) => CallToolResult::structured(data),
        Err(Refusal::Written(data)) => CallToolResult::structured_error(data),
        Err(Refusal::Message(message)) => CallToolResult::error(vec![ContentBlock::text(message)]),
    }
}

#[tool_router(router = tool_router, vis = "pub(crate)")]
impl BundleServer {
    #[tool(
        name = "write",
        description = "Create or change a record. operation `new` scaffolds a record (type, title, optional description, kind, owner, body); `set` changes one field (reference, key, value) or replaces one body section (reference, heading, text)."
    )]
    pub(crate) fn write(&self, Parameters(call): Parameters<WriteCall>) -> CallToolResult {
        let args = WriteArgs::try_from(call).map_err(Refusal::from);
        shaped(args.and_then(|args| run_write(&self.docs_dir, &args)))
    }

    #[tool(
        name = "read",
        description = "Read the bundle. operation `records` returns the in-force records, filtered by `topic`, by `links_to` / `impact` for the records that depend on one, or by `cites` for those citing a path; `guide` reads the authoring guide: `list` the skills and topics, or a `skill`'s SKILL.md (default living-docs), or one `topic` of it."
    )]
    pub(crate) fn read(&self, Parameters(call): Parameters<ReadCall>) -> CallToolResult {
        let args = ReadArgs::try_from(call);
        shaped(args.and_then(|args| run_read(&self.docs_dir, &args)))
    }

    #[tool(
        name = "manage",
        description = "Maintain the bundle. `index` regenerates indexes; `fmt` canonicalizes frontmatter (check_only reports); `view` splices Mermaid text into an architecture view's generated region; `export_view` returns a flat state view's TLA+ module as text."
    )]
    pub(crate) fn manage(&self, Parameters(call): Parameters<ManageCall>) -> CallToolResult {
        let docs_dir = &self.docs_dir;
        let args = match ManageArgs::try_from(call) {
            Ok(args) => args,
            Err(message) => return shaped(Err::<Value, _>(message)),
        };
        match &args {
            ManageArgs::Index(args) => shaped(run_index(docs_dir, args)),
            ManageArgs::Fmt(args) => shaped(run_fmt(docs_dir, args)),
            ManageArgs::View(args) => shaped(run_view(docs_dir, args)),
            ManageArgs::ExportView(args) => export_view::run(docs_dir, args),
        }
    }

    #[tool(
        name = "check",
        description = "Run the gate over the bundle. The report (ok, violations, advisories) is the result, also when the gate fails."
    )]
    pub(crate) fn check(&self, Parameters(args): Parameters<CheckArgs>) -> CallToolResult {
        shaped(run_check(&self.docs_dir, &args))
    }
}
