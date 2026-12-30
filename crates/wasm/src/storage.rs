//! Browser `localStorage` adapter for the workspace repository port.
use sb_kernel::{DomainError, Outcome};
use sb_workspace::WorkspaceRepository;

pub const KEY: &str = "settlebrief.v1";
const ASIDE: &str = "settlebrief.v1.unreadable";

pub struct Local;

fn refused() -> DomainError {
    DomainError::new("storage", "the browser refused storage access")
}

fn storage() -> Outcome<web_sys::Storage> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .ok_or_else(refused)
}

fn set(key: &str, value: &str) -> Outcome<()> {
    storage()?.set_item(key, value).map_err(|_| refused())
}

impl WorkspaceRepository for Local {
    fn read(&self) -> Outcome<Option<String>> {
        storage()?.get_item(KEY).map_err(|_| refused())
    }
    fn write(&mut self, stored: &str) -> Outcome<()> {
        set(KEY, stored)
    }
    fn quarantine(&mut self, stored: &str) -> Outcome<()> {
        set(ASIDE, stored)
    }
}
