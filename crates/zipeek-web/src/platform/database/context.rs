use super::failure::DatabaseFailure;
use yew::Callback;
use zipeek_services::dictionary::DatabaseInfo;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DatabaseStatus {
    Loading,
    Ready(DatabaseInfo),
    Failed(DatabaseFailure),
}

#[derive(Clone, PartialEq)]
pub struct DatabaseCommands(Callback<()>);

impl DatabaseCommands {
    pub fn new(retry: Callback<()>) -> Self {
        Self(retry)
    }

    pub fn retry(&self) {
        self.0.emit(());
    }
}
