use super::dictionary::use_dictionary;

use zipeek_services::hanzi::HanziRepository;

#[yew::hook]
pub fn use_hanzi_repository() -> HanziRepository {
    let dictionary = use_dictionary();
    let database = dictionary
        .database()
        .expect("HanziRepository requires a ready DatabaseBoundary");
    HanziRepository::new(&database)
}
