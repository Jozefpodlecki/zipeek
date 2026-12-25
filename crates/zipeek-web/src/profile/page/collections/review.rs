use super::character_review::CharacterReview;
use super::resource::*;
use crate::courses::use_material_repository;
use crate::platform::service_hooks::use_database_service;
use crate::shared::notifications::Revision;
use crate::shared::ui::*;
use yew::prelude::*;
use zipeek_core::material::MaterialSet;
use zipeek_services::materials::CharacterSetRepository;
use zipeek_ui::feedback::LoadingState;

#[derive(Properties, PartialEq)]
pub struct CollectionReviewProps {
    pub set: MaterialSet,
    pub on_close: Callback<MouseEvent>,
}

#[function_component(CollectionReview)]
pub fn collection_review(props: &CollectionReviewProps) -> Html {
    let personal = use_database_service();
    let materials = use_material_repository();
    let repository = CharacterSetRepository::new(personal, materials);
    let revision = use_reducer(Revision::default);
    let resource = use_collection_resource(
        (repository, props.set.id.clone(), *revision),
        |(repository, id, _)| async move { repository.read_set(&id).await },
    );
    let retry = Callback::from(move |_: MouseEvent| revision.dispatch(()));
    match resource {
        CollectionResource::Loading => html! {
            <LoadingState
                class="grid place-items-center p-6"
                label="Loading review"
            />
        },
        CollectionResource::Failed(error) => html! {
            <ErrorState
                error={ErrorPresentation {
                title: "Review unavailable".into(), message: "Try loading this collection again.".into(),
                code: "profile-material-review", details: Some(error.to_string()), recovery: ErrorRecovery::Retry,
            }}
                on_retry={retry}
                retry_icon_only={true}
            />
        },
        CollectionResource::Ready(set) => html! {
            <CharacterReview
                key={set.id.clone()}
                set={(*set).clone()}
                on_close={props.on_close.clone()}
            />
        },
    }
}
