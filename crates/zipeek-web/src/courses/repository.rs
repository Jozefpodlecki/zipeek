use crate::platform::database::hooks::use_dictionary;

pub use zipeek_services::materials::*;

#[yew::hook]
pub fn use_material_repository() -> MaterialRepository {
    let dictionary = use_dictionary();
    let database = dictionary
        .database()
        .expect("MaterialRepository requires a ready DatabaseBoundary");
    MaterialRepository::new(&database)
}
