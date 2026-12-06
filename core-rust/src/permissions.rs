use crate::{CodeBoostError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Approval {
    Granted,
    Denied,
}

pub fn require_approval(approval: Approval, action: &str) -> Result<()> {
    match approval {
        Approval::Granted => Ok(()),
        Approval::Denied => Err(CodeBoostError::new(format!(
            "Action '{action}' was not approved"
        ))),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionRisk {
    ReadOnly,
    Write,
    Destructive,
    ExternalExecution,
}

impl ActionRisk {
    pub fn requires_approval(self) -> bool {
        matches!(self, Self::Write | Self::Destructive | Self::ExternalExecution)
    }
}
