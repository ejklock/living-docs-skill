//! Whether a listed record is history, for the one read that shows retired
//! records beside live ones.

use crate::commands::in_force::is_in_force;
use crate::record::ExtractedRecord;

/// A record's status and whether its doc type retires it: a status alone does
/// not tell, since each type has its own retiring values.
pub(crate) struct Standing {
    pub status: Option<String>,
    pub retired: bool,
}

impl Standing {
    pub(super) fn of(record: &ExtractedRecord) -> Self {
        Self {
            status: record.status.clone(),
            retired: !is_in_force(record),
        }
    }

    /// The status that retired the record, or `None` for a live one.
    pub(super) fn retired_by(&self) -> Option<&str> {
        self.status.as_deref().filter(|_| self.retired)
    }
}
