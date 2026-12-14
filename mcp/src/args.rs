//! The typed arguments the handlers consume. A grouped tool's call arrives as a
//! flat parameter set (see `flat`) and converts into one of these enums, so the
//! handlers see only the parameters their operation takes.

mod flat;

pub use flat::{ManageCall, ReadCall, WriteCall};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What one operation takes: its required and optional parameters, and a call
/// that is accepted.
struct Rule {
    tool: &'static str,
    operation: &'static str,
    required: &'static [&'static str],
    optional: &'static [&'static str],
    example: &'static str,
}

impl Rule {
    fn of(
        tool: &'static str,
        operation: &'static str,
        (required, optional): (&'static [&'static str], &'static [&'static str]),
        example: &'static str,
    ) -> Self {
        Self {
            tool,
            operation,
            required,
            optional,
            example,
        }
    }

    fn refuse(&self, reason: String) -> String {
        let (tool, operation, example) = (self.tool, self.operation, self.example);
        format!("{tool} {operation}: {reason}. Example call: {example}")
    }

    fn missing(&self, name: &str) -> String {
        self.refuse(format!("missing `{name}`"))
    }

    fn takes(&self) -> String {
        let all = self.required.iter().chain(self.optional);
        all.map(|name| format!("`{name}`"))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Refuses a parameter this operation does not take, then a required one that is absent.
    fn check(&self, given: &[String]) -> Result<(), String> {
        let has = |names: &[&str], name: &str| names.contains(&name);
        let allowed = |name: &&String| has(self.required, name) || has(self.optional, name);
        if let Some(name) = given.iter().find(|name| !allowed(name)) {
            let takes = self.takes();
            return Err(self.refuse(format!(
                "`{name}` is not a parameter of it; it takes {takes}"
            )));
        }
        let absent = |name: &&&str| !given.iter().any(|given| given == **name);
        match self.required.iter().find(absent) {
            Some(name) => Err(self.missing(name)),
            None => Ok(()),
        }
    }

    fn need<T>(&self, value: Option<T>, name: &str) -> Result<T, String> {
        value.ok_or_else(|| self.missing(name))
    }
}

/// The names of the parameters a call carries, the operation aside.
fn given<T: Serialize>(call: &T) -> Vec<String> {
    let Ok(Value::Object(fields)) = serde_json::to_value(call) else {
        return Vec::new();
    };
    let set = |(name, value): &(String, Value)| name != "operation" && !value.is_null();
    fields
        .into_iter()
        .filter(set)
        .map(|(name, _)| name)
        .collect()
}

/// A write call after validation: the operation and its parameters.
pub enum WriteArgs {
    New(NewArgs),
    Set(SetArgs),
}

pub struct NewArgs {
    pub doc_type: String,
    pub title: String,
    pub description: Option<String>,
    pub kind: Option<String>,
    pub owner: Option<String>,
    pub body: Option<String>,
    pub dir: Option<String>,
}

/// Field form: `reference`, `key`, `value`. Section form: `reference`, `heading`, `text`.
pub struct SetArgs {
    pub reference: String,
    pub key: Option<String>,
    pub value: Option<String>,
    pub heading: Option<String>,
    pub text: Option<String>,
}

/// A read call after validation: the operation and its parameters.
pub enum ReadArgs {
    Records(RecordsArgs),
    Guide(GuideArgs),
    Imports(ImportsArgs),
}

/// The directory to read and how many path segments below it a node keeps.
pub struct ImportsArgs {
    pub dir: String,
    pub depth: usize,
}

pub struct GuideArgs {
    pub skill: Option<String>,
    pub topic: Option<String>,
    pub list: bool,
}

pub struct RecordsArgs {
    pub topic: Option<String>,
    pub full: bool,
    pub contract: bool,
    pub all: bool,
    pub links_to: Option<String>,
    pub impact: Option<String>,
    pub cites: Option<String>,
}

/// A manage call after validation: the operation and its parameters.
pub enum ManageArgs {
    Index(IndexArgs),
    Fmt(FmtArgs),
    View(ViewArgs),
    ExportView(ExportViewArgs),
}

/// The formats `export_view` can write.
#[derive(Clone, Copy, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline)]
pub enum ExportFormat {
    Tla,
}

pub struct ExportViewArgs {
    pub view: String,
    pub format: ExportFormat,
}

pub struct ViewArgs {
    pub view: String,
    pub inputs: Vec<String>,
    pub command: Option<String>,
    pub mermaid: String,
}

pub struct IndexArgs {
    pub doc_type: Option<String>,
}

pub struct FmtArgs {
    pub check_only: bool,
}

#[derive(Deserialize, JsonSchema)]
pub struct CheckArgs {
    /// Also require an owner on the types that carry one.
    #[serde(default)]
    pub require_owner: bool,
}
