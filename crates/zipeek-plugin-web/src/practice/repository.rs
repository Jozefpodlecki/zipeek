use crate::contexts::dictionary::use_dictionary;

use zipeek_services::practice::PracticeRepository;

#[yew::hook]
pub fn use_practice_repository() -> PracticeRepository {
    let dictionary = use_dictionary();
    let database = dictionary
        .database()
        .expect("PracticeRepository requires a ready DatabaseBoundary");
    (*yew::use_memo(database, PracticeRepository::new)).clone()
}
