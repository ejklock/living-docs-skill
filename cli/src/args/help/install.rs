//! Help text of the install and uninstall verbs and their nested subcommands.

pub(crate) const INSTALL_ABOUT: &str = "Places skills or hooks into a project.";
pub(crate) const INSTALL_EXAMPLES: &[&str] = &[
    "living-docs manage install skills --harness claude",
    "living-docs manage install hooks",
];

pub(crate) const UNINSTALL_ABOUT: &str = "Removes what `manage install hooks` placed.";
pub(crate) const UNINSTALL_EXAMPLES: &[&str] = &["living-docs manage uninstall hooks"];

pub(crate) const INSTALL_SKILLS_ABOUT: &str =
    "Places the embedded skill directories into a harness's skills directory.";
pub(crate) const INSTALL_SKILLS_EXAMPLES: &[&str] = &[
    "living-docs manage install skills --harness claude",
    "living-docs manage install skills --project",
];

pub(crate) const INSTALL_HOOKS_ABOUT: &str =
    "Writes the session-teaching hook, the opt-in, non-blocking decision-prompt nudge (a PostToolUse hook after code edits, once per commit cycle) and the pre-commit doc-gate into a project.";
pub(crate) const INSTALL_HOOKS_EXAMPLES: &[&str] = &[
    "living-docs manage install hooks",
    "living-docs manage install hooks --dir ./my-project",
];

pub(crate) const UNINSTALL_HOOKS_ABOUT: &str = "Removes what `manage install hooks` placed.";
pub(crate) const UNINSTALL_HOOKS_EXAMPLES: &[&str] = &[
    "living-docs manage uninstall hooks",
    "living-docs manage uninstall hooks --dir ./my-project",
];
