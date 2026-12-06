use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::permissions::{require_approval, Approval};
use crate::workspace::Workspace;
use crate::{CodeBoostError, Result};

#[derive(Debug, Clone, Copy)]
pub enum Toolchain {
    Rust,
    Python3,
    Node,
}

pub struct CompilerGuard;

impl CompilerGuard {
    fn executable(toolchain: Toolchain) -> &'static str {
        match toolchain {
            Toolchain::Rust => "rustc",
            Toolchain::Python3 => "python3",
            Toolchain::Node => "node",
        }
    }

    pub fn probe(toolchain: Toolchain) -> Result<String> {
        let output = Command::new(Self::executable(toolchain))
            .arg("--version")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| CodeBoostError::new(format!("Toolchain unavailable: {e}")))?;
        if !output.status.success() {
            return Err(CodeBoostError::new("Toolchain version check failed"));
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    /// Runs only the fixed Cargo validation command; never accepts a user-provided shell string.
    pub fn cargo_check(workspace: &Workspace, timeout: Duration, approval: Approval) -> Result<()> {
        require_approval(approval, "Cargo validation (may invoke project build scripts)")?;
        Self::run_fixed(
            Command::new("cargo").args(["check", "--workspace", "--offline"]),
            workspace,
            timeout,
        )
    }

    pub fn cargo_test(workspace: &Workspace, timeout: Duration, approval: Approval) -> Result<()> {
        require_approval(approval, "Cargo tests (executes test code and build scripts)")?;
        Self::run_fixed(
            Command::new("cargo").args(["test", "--workspace", "--offline"]),
            workspace,
            timeout,
        )
    }

    pub fn cargo_build(workspace: &Workspace, timeout: Duration, approval: Approval) -> Result<()> {
        require_approval(approval, "Cargo build (may invoke project build scripts)")?;
        Self::run_fixed(
            Command::new("cargo").args(["build", "--workspace", "--offline"]),
            workspace,
            timeout,
        )
    }

    fn run_fixed(command: &mut Command, workspace: &Workspace, timeout: Duration) -> Result<()> {
        command.current_dir(workspace.root())
            .stdin(Stdio::null())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit());
        let mut child = command.spawn()
            .map_err(|e| CodeBoostError::new(format!("Could not start fixed toolchain command: {e}")))?;
        let started = Instant::now();
        loop {
            if let Some(status) = child.try_wait()? {
                if status.success() { return Ok(()); }
                return Err(CodeBoostError::new(format!("Toolchain exited with status {status}")));
            }
            if started.elapsed() >= timeout {
                let _ = child.kill();
                let _ = child.wait();
                return Err(CodeBoostError::new("Toolchain process timed out and was terminated"));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}
