use super::IconAssociation;

mod bootstrap;
mod extra;
mod feather;
mod font_awesome_regular;
mod font_awesome_solid;
mod heroicons_mini_solid;
mod heroicons_outline;
mod heroicons_solid;
mod lipis_flag_icons_1_x_1;
mod lipis_flag_icons_4_x_3;
mod lucide;
mod octicons;
mod simple_icons;

pub(super) const ASSOCIATIONS: &[&[IconAssociation]] = &[
    bootstrap::ASSOCIATIONS,
    extra::ASSOCIATIONS,
    feather::ASSOCIATIONS,
    font_awesome_regular::ASSOCIATIONS,
    font_awesome_solid::ASSOCIATIONS,
    heroicons_mini_solid::ASSOCIATIONS,
    heroicons_outline::ASSOCIATIONS,
    heroicons_solid::ASSOCIATIONS,
    lipis_flag_icons_1_x_1::ASSOCIATIONS,
    lipis_flag_icons_4_x_3::ASSOCIATIONS,
    lucide::ASSOCIATIONS,
    octicons::ASSOCIATIONS,
    simple_icons::ASSOCIATIONS,
];
