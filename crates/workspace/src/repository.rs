//! Repository port for the Workspace aggregate, and the rules for reopening it.
use crate::Workspace;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use sb_kernel::{DomainError, Outcome};

/// Durable storage for one workspace. Adapters move opaque text and decide nothing.
pub trait WorkspaceRepository {
    fn read(&self) -> Outcome<Option<String>>;
    fn write(&mut self, stored: &str) -> Outcome<()>;
    /// Keep an unreadable copy aside, apart from the one `write` replaces.
    fn quarantine(&mut self, stored: &str) -> Outcome<()>;
}

/// What was found when the application started.
#[derive(Debug)]
pub enum Restored {
    Nothing,
    Resumed(Box<Workspace>),
    /// Saved work exists but cannot be opened. `kept` says a copy was set aside;
    /// when it is false the original must not be overwritten.
    Unreadable {
        kept: bool,
    },
}

fn parse(stored: &str) -> Outcome<Workspace> {
    let bytes = STANDARD
        .decode(stored)
        .map_err(|e| DomainError::new("bad_file", e.to_string()))?;
    Workspace::load(&bytes)
}

pub fn restore(repository: &mut dyn WorkspaceRepository) -> Restored {
    let Ok(Some(stored)) = repository.read() else {
        return Restored::Nothing;
    };
    match parse(&stored) {
        Ok(workspace) => Restored::Resumed(Box::new(workspace)),
        Err(_) => Restored::Unreadable {
            kept: repository.quarantine(&stored).is_ok(),
        },
    }
}

/// Reopen what is stored, for adopting a save made elsewhere. Changes nothing.
pub fn reopen(repository: &dyn WorkspaceRepository) -> Outcome<Workspace> {
    let stored = repository
        .read()?
        .ok_or_else(|| DomainError::new("no_workspace", "nothing is stored"))?;
    parse(&stored)
}

pub fn store(repository: &mut dyn WorkspaceRepository, workspace: &Workspace) -> Outcome<()> {
    repository.write(&STANDARD.encode(workspace.save()))
}
