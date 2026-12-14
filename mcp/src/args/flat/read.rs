//! The input of the `read` tool: the flat parameter set, the rules per
//! operation and the conversion into the typed arguments.

use crate::args::{given, GuideArgs, ReadArgs, RecordsArgs, Rule};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The operations of the `read` tool.
#[derive(Clone, Copy, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline)]
pub enum ReadOperation {
    Records,
    Guide,
}

impl ReadOperation {
    fn rule(self) -> Rule {
        let (operation, optional, example): (_, &[_], _) = match self {
            Self::Records => (
                "records",
                &[
                    "topic", "full", "contract", "all", "links_to", "impact", "cites",
                ],
                r#"{"operation":"records","topic":"billing"}"#,
            ),
            Self::Guide => (
                "guide",
                &["skill", "topic", "list"],
                r#"{"operation":"guide","topic":"adr"}"#,
            ),
        };
        Rule::of("read", operation, (&[], optional), example)
    }
}

/// The input of the `read` tool.
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReadCall {
    /// `records` returns the in-force records: active only, supersede chains collapsed to the head; `guide` returns the authoring guide: list the skills and topics, a skill's SKILL.md, or one topic.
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
        })
    }
}
