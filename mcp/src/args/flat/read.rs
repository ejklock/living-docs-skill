//! The input of the `read` tool: the flat parameter set, the rules per
//! operation and the conversion into the typed arguments.

use crate::args::{given, GuideArgs, ImportsArgs, ReadArgs, RecordsArgs, Rule};
use schemars::{JsonSchema, Schema};
use serde::{Deserialize, Serialize};

/// The operations of the `read` tool.
#[derive(Clone, Copy, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline)]
pub enum ReadOperation {
    Records,
    Guide,
    Imports,
}

impl ReadOperation {
    fn rule(self) -> Rule {
        let (operation, required, optional, example): (_, &[_], &[_], _) = match self {
            Self::Records => (
                "records",
                &[],
                &[
                    "topic", "full", "contract", "all", "links_to", "impact", "cites",
                ],
                r#"{"operation":"records","topic":"billing"}"#,
            ),
            Self::Guide => (
                "guide",
                &[],
                &["skill", "topic", "list"],
                r#"{"operation":"guide","topic":"adr"}"#,
            ),
            Self::Imports => (
                "imports",
                &["dir"],
                &["depth"],
                r#"{"operation":"imports","dir":"src"}"#,
            ),
        };
        Rule::of("read", operation, (required, optional), example)
    }
}

/// Drops the `format` and `minimum` a `usize` publishes from a whole-number
/// property: the core refuses a value below its own bound.
///
/// # Arguments
/// * `schema` - The property's schema, edited in place.
fn without_bounds(schema: &mut Schema) {
    schema.remove("format");
    schema.remove("minimum");
}

/// The input of the `read` tool.
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReadCall {
    /// `records` returns the in-force records: active only, supersede chains collapsed to the head; `guide` the authoring guide; `imports` the import graph of `dir`.
    operation: ReadOperation,
    /// `records`: keep records where every term starts a word of the title, description or body. `guide`: one topic of the skill, such as `adr`; omitted returns the skill's SKILL.md.
    topic: Option<String>,
    /// `records`: return each record's full body.
    full: Option<bool>,
    /// `records`: return each body without its detail-tier sections.
    contract: Option<bool>,
    /// `records`: include the retired records (superseded, deprecated, closed, done) that are withheld by default, `links_to`, `impact` and `cites` included.
    all: Option<bool>,
    /// `records`: only the live records whose body links this record (`TYPE/NNNN`).
    links_to: Option<String>,
    /// `records`: every live record that reaches this record (`TYPE/NNNN`) through links, nearest first.
    impact: Option<String>,
    /// `records`: only the live records that cite this repository-relative path in inline code; a directory includes what lies below it. Excludes `topic`, `links_to`, `impact`.
    cites: Option<String>,
    /// `guide`: the skill to read; defaults to `living-docs`.
    skill: Option<String>,
    /// `guide`: list every skill with its topics; excludes `skill` and `topic`.
    list: Option<bool>,
    /// `imports`: the directory to read, from the repository root; `.` is the whole repository.
    dir: Option<String>,
    /// `imports`: how many path segments below `dir` a node keeps; at least 1, default 1.
    #[schemars(transform = without_bounds)]
    depth: Option<usize>,
}

impl TryFrom<ReadCall> for ReadArgs {
    type Error = String;

    fn try_from(call: ReadCall) -> Result<Self, String> {
        let flag = |value: Option<bool>| value.unwrap_or(false);
        let rule = call.operation.rule();
        rule.check(&given(&call))?;
        Ok(match call.operation {
            ReadOperation::Records => Self::Records(RecordsArgs {
                topic: call.topic,
                full: flag(call.full),
                contract: flag(call.contract),
                all: flag(call.all),
                links_to: call.links_to,
                impact: call.impact,
                cites: call.cites,
            }),
            ReadOperation::Guide => Self::Guide(GuideArgs {
                skill: call.skill,
                topic: call.topic,
                list: flag(call.list),
            }),
            ReadOperation::Imports => Self::Imports(ImportsArgs {
                dir: rule.need(call.dir, "dir")?,
                depth: call.depth.unwrap_or(1),
            }),
        })
    }
}
