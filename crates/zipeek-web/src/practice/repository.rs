use crate::platform::database::hooks::use_dictionary;

pub use zipeek_services::practice::*;

#[yew::hook]
pub fn use_practice_repository() -> PracticeRepository {
    let dictionary = use_dictionary();
    let database = dictionary
        .database()
        .expect("PracticeRepository requires a ready DatabaseBoundary");
    PracticeRepository::new(&database)
}
