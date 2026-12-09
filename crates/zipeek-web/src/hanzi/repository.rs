use crate::platform::database::hooks::use_dictionary;

pub use zipeek_services::hanzi::*;

#[yew::hook]
pub fn use_hanzi_repository() -> HanziRepository {
    let dictionary = use_dictionary();
    let database = dictionary
        .database()
        .expect("HanziRepository requires a ready DatabaseBoundary");
    HanziRepository::new(&database)
}
