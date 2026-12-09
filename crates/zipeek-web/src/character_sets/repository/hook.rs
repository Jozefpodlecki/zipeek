use crate::courses::use_material_repository;
use crate::platform::service_hooks::use_database_service;
use yew::prelude::*;

use super::CharacterSetRepository;

#[hook]
pub fn use_character_set_repository() -> CharacterSetRepository {
    CharacterSetRepository::new(use_database_service(), use_material_repository())
}
