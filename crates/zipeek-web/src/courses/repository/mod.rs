mod characters;
mod grammar;
mod pinyin;

pub use characters::*;
pub use grammar::*;
pub use pinyin::*;

use crate::platform::database::queries::Database;

#[derive(Clone, PartialEq)]
pub struct CourseRepository(Database);

impl CourseRepository {
    pub fn new(database: &Database) -> Self {
        Self(database.clone())
    }
}

#[yew::hook]
pub fn use_course_repository() -> CourseRepository {
    let dictionary = crate::platform::database::hooks::use_dictionary();
    let database = dictionary
        .database()
        .expect("CourseRepository requires a ready DatabaseBoundary");
    CourseRepository::new(&database)
}
