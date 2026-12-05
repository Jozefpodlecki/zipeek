mod abstract_concepts;
mod activities;
mod animals;
mod body;
mod buildings;
mod clothing;
mod commerce;
mod communication;
mod conflict;
mod countries;
mod drinks;
mod education;
mod emotions;
mod finance;
mod food;
mod geography;
mod health;
mod household;
mod index;
mod model;
mod plants;
mod science;
mod sports;
mod technology;
mod time;
mod tools;
mod transport;
mod weather;

pub use index::{all_words, spellings, stats};
pub(super) use index::associated;
pub use model::{AssociationKind, CatalogueStats, IconWord};
use model::{IconAssociation, MappedWord};

const DOMAINS: &[&[IconAssociation]] = &[
    abstract_concepts::ASSOCIATIONS,
    activities::ASSOCIATIONS,
    animals::ASSOCIATIONS,
    body::ASSOCIATIONS,
    buildings::ASSOCIATIONS,
    clothing::ASSOCIATIONS,
    commerce::ASSOCIATIONS,
    communication::ASSOCIATIONS,
    conflict::ASSOCIATIONS,
    countries::ASSOCIATIONS,
    drinks::ASSOCIATIONS,
    education::ASSOCIATIONS,
    emotions::ASSOCIATIONS,
    finance::ASSOCIATIONS,
    food::ASSOCIATIONS,
    geography::ASSOCIATIONS,
    health::ASSOCIATIONS,
    household::ASSOCIATIONS,
    plants::ASSOCIATIONS,
    science::ASSOCIATIONS,
    sports::ASSOCIATIONS,
    technology::ASSOCIATIONS,
    time::ASSOCIATIONS,
    tools::ASSOCIATIONS,
    transport::ASSOCIATIONS,
    weather::ASSOCIATIONS,
];
