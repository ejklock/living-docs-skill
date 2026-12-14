//! The flat parameter set each grouped tool publishes: an `operation` enum and
//! every parameter once. A rules table per operation says which parameters it
//! needs and which it allows; the conversion into the typed arguments refuses
//! anything else with a message naming the operation, the parameter and an
//! example call.

mod read;

pub use read::ReadCall;

use super::{
    given, ExportFormat, ExportViewArgs, FmtArgs, IndexArgs, ManageArgs, NewArgs, Rule, SetArgs,
    ViewArgs, WriteArgs,
};
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::borrow::Cow;

/// The operations of the `write` tool.
#[derive(Clone, Copy, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline)]
pub enum WriteOperation {
    New,
    Set,
}

impl WriteOperation {
    fn rule(self) -> Rule {
        let (operation, required, optional, example): (_, &[_], &[_], _) = match self {
            Self::New => (
                "new",
                &["type", "title"],
                &["description", "kind", "owner", "body", "dir"],
                r#"{"operation":"new","type":"adr","title":"Use postgres"}"#,
            ),
            Self::Set => (
                "set",
                &["reference"],
                &["key", "value", "heading", "text"],
                r#"{"operation":"set","reference":"adr/0001","key":"status","value":"Accepted"}"#,
            ),
        };
        Rule::of("write", operation, (required, optional), example)
    }
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct WriteFields {
    /// `new` scaffolds a record of a type and refreshes its index; `set` sets one field of a record or replaces one body section.
    operation: WriteOperation,
    /// `new`: the record type token, such as `adr` or `issue`.
    #[serde(rename = "type")]
    doc_type: Option<String>,
    /// `new`: the record title.
    title: Option<String>,
    /// `new`: the one-sentence description for the frontmatter.
    description: Option<String>,
    /// `new`: the kind, for the types that take one.
    kind: Option<String>,
    /// `new`: the owner for the frontmatter. When omitted on a type that requires an owner, the server seeds the git user.name, else user.email, of the bundle's repository.
    owner: Option<String>,
    /// `new`: the prose below the title heading; frontmatter is never part of it.
    body: Option<String>,
    /// `new`, for the nested types (such as `domain`): the folder below the type's own, `a/b` for `docs/context/a/b/`, each segment a slug.
    dir: Option<String>,
    /// `set`: a record reference, `TYPE/NNNN`, a bare `NNNN`, or a path inside the bundle.
    reference: Option<String>,
    /// `set` field form: the frontmatter field to set, such as `status` or `description`; with `value`.
    key: Option<String>,
    /// `set` field form: the new value of the field.
    value: Option<String>,
    /// `set` section form: the body section heading to replace or append; with `text`.
    heading: Option<String>,
    /// `set` section form: the section text, as prose.
    text: Option<String>,
}

/// The input of the `write` tool; the raw object is checked first, so the
/// removed `supersede` is refused whatever the order of the call's keys.
pub struct WriteCall(WriteFields);

impl JsonSchema for WriteCall {
    fn schema_name() -> Cow<'static, str> {
        WriteFields::schema_name()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        WriteFields::json_schema(generator)
    }
}

impl<'de> Deserialize<'de> for WriteCall {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = Value::deserialize(deserializer)?;
        if raw.get("operation").and_then(Value::as_str) == Some("supersede") {
            return Err(D::Error::custom(
                "write supersede was removed; retire a record with `write set <ref> status Deprecated`",
            ));
        }
        let fields = WriteFields::deserialize(raw).map_err(D::Error::custom);
        fields.map(Self)
    }
}

impl TryFrom<WriteCall> for WriteArgs {
    type Error = String;

    fn try_from(call: WriteCall) -> Result<Self, String> {
        let call = call.0;
        let rule = call.operation.rule();
        rule.check(&given(&call))?;
        Ok(match call.operation {
            WriteOperation::New => Self::New(NewArgs {
                doc_type: rule.need(call.doc_type, "type")?,
                title: rule.need(call.title, "title")?,
                description: call.description,
                kind: call.kind,
                owner: call.owner,
                body: call.body,
                dir: call.dir,
            }),
            WriteOperation::Set => Self::Set(SetArgs {
                reference: rule.need(call.reference, "reference")?,
                key: call.key,
                value: call.value,
                heading: call.heading,
                text: call.text,
            }),
        })
    }
}

/// The operations of the `manage` tool.
#[derive(Clone, Copy, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline)]
pub enum ManageOperation {
    Index,
    Fmt,
    View,
    ExportView,
}

impl ManageOperation {
    fn rule(self) -> Rule {
        let (operation, required, optional, example): (_, &[_], &[_], _) = match self {
            Self::Index => (
                "index",
                &[],
                &["type"],
                r#"{"operation":"index","type":"adr"}"#,
            ),
            Self::Fmt => (
                "fmt",
                &[],
                &["check_only"],
                r#"{"operation":"fmt","check_only":true}"#,
            ),
            Self::View => (
                "view",
                &["view", "inputs", "mermaid"],
                &["command"],
                r#"{"operation":"view","view":"architecture/overview","inputs":["src/**/*.rs"],"command":"make diagram","mermaid":"graph TD; A-->B"}"#,
            ),
            Self::ExportView => (
                "export_view",
                &["view", "format"],
                &[],
                r#"{"operation":"export_view","view":"architecture/order-lifecycle","format":"tla"}"#,
            ),
        };
        Rule::of("manage", operation, (required, optional), example)
    }
}

/// The input of the `manage` tool.
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ManageCall {
    /// `index` regenerates the index of one type, or of every type; `fmt` canonicalizes record frontmatter, or only reports what would change; `view` splices Mermaid text into an architecture view's generated region and stamps it with its input globs and their hash; `export_view` exports a flat state view as a model-checker module, returned as text.
    operation: ManageOperation,
    /// `index`: the record type token; omitted regenerates every type.
    #[serde(rename = "type")]
    doc_type: Option<String>,
    /// `fmt`: report the records that would change without writing any.
    check_only: Option<bool>,
    /// `view`, `export_view`: the view, `view/<slug>`, `architecture/<slug>` or its path.
    view: Option<String>,
    /// `view`: the globs, from the repository root, whose files the region is generated from; at least one.
    inputs: Option<Vec<String>>,
    /// `view`: the command that regenerates the text, recorded in the marker and never run. Required when the view has no region yet; omitted keeps the existing one.
    command: Option<String>,
    /// `view`: the Mermaid text; already fenced or not.
    mermaid: Option<String>,
    /// `export_view`: the module format; only `tla`.
    format: Option<ExportFormat>,
}

impl TryFrom<ManageCall> for ManageArgs {
    type Error = String;

    fn try_from(call: ManageCall) -> Result<Self, String> {
        let rule = call.operation.rule();
        rule.check(&given(&call))?;
        Ok(match call.operation {
            ManageOperation::Index => Self::Index(IndexArgs {
                doc_type: call.doc_type,
            }),
            ManageOperation::Fmt => Self::Fmt(FmtArgs {
                check_only: call.check_only.unwrap_or(false),
            }),
            ManageOperation::View => Self::View(ViewArgs {
                view: rule.need(call.view, "view")?,
                inputs: rule.need(call.inputs, "inputs")?,
                command: call.command,
                mermaid: rule.need(call.mermaid, "mermaid")?,
            }),
            ManageOperation::ExportView => Self::ExportView(ExportViewArgs {
                view: rule.need(call.view, "view")?,
                format: rule.need(call.format, "format")?,
            }),
        })
    }
}
