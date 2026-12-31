use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use zipeek_application::service_providers::*;
use zipeek_services::RuntimeKind;

use crate::settings::*;

use super::state::*;

#[derive(Clone)]
pub struct ProviderConfiguration {
    draft: UseReducerHandle<ProviderDraft>,
    preferences: PreferencesService,
    runtime: RuntimeKind,
}

impl ProviderConfiguration {
    pub fn choice(&self) -> ProviderChoice {
        self.draft.choice()
    }

    pub fn choices(&self) -> impl Iterator<Item = ProviderChoice> {
        let runtime = self.runtime;
        ProviderChoice::ALL
            .into_iter()
            .filter(move |choice| choice.permitted_on(runtime))
    }

    pub fn address(&self) -> String {
        self.draft.address().to_owned()
    }

    pub fn port(&self) -> String {
        self.draft.port().to_owned()
    }

    pub fn origin(&self) -> Option<String> {
        match self.draft.provider() {
            Ok(AiProvider::Remote { host }) => Some(host.https_origin()),
            _ => None,
        }
    }

    pub fn feedback(&self) -> Option<&ProviderFeedback> {
        self.draft.feedback()
    }

    pub fn is_dirty(&self) -> bool {
        self.draft.is_dirty()
    }

    pub fn can_save(&self) -> bool {
        self.draft.can_save()
    }

    pub fn validation_error(&self) -> Option<RemoteHostError> {
        self.draft.provider().err()
    }

    pub fn on_select(&self) -> Callback<AttrValue> {
        let draft = self.draft.clone();
        let runtime = self.runtime;
        Callback::from(move |value: AttrValue| {
            if let Some(choice) = ProviderChoice::ALL
                .into_iter()
                .find(|choice| choice.key() == value.as_str() && choice.permitted_on(runtime))
            {
                draft.dispatch(ProviderAction::Choose(choice));
            }
        })
    }

    pub fn on_address(&self) -> Callback<InputEvent> {
        let draft = self.draft.clone();
        Callback::from(move |event: InputEvent| {
            let input = event.target_unchecked_into::<HtmlInputElement>();
            draft.dispatch(ProviderAction::Address(input.value()));
        })
    }

    pub fn on_port(&self) -> Callback<InputEvent> {
        let draft = self.draft.clone();
        Callback::from(move |event: InputEvent| {
            let input = event.target_unchecked_into::<HtmlInputElement>();
            draft.dispatch(ProviderAction::Port(input.value()));
        })
    }

    pub fn on_submit(&self) -> Callback<SubmitEvent> {
        let configuration = self.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            let configuration = configuration.clone();
            spawn_local(async move {
                configuration.save().await;
            });
        })
    }

    async fn save(&self) {
        if !self.can_save() {
            return;
        }
        let result = self.persist().await;
        self.draft.dispatch(ProviderAction::SaveCompleted(result));
    }

    async fn persist(&self) -> Result<AiProvider, ProviderConfigurationError> {
        let provider = self.draft.provider()?;
        self.preferences
            .set_ai_provider_preference(self.runtime, provider.clone())
            .await?;
        Ok(provider)
    }
}

#[hook]
pub fn use_provider_configuration(runtime: RuntimeKind) -> ProviderConfiguration {
    let preferences = use_preferences_service();
    let saved = use_preferences()
        .effective_ai_provider(runtime)
        .unwrap_or_else(|| AiProvider::default_for(runtime));
    let draft = {
        let preferences = preferences.clone();
        use_reducer(move || {
            ProviderDraft::new(preferences.ai_provider_preference(runtime), runtime)
        })
    };
    {
        let draft = draft.clone();
        use_effect_with(saved, move |saved| {
            draft.dispatch(ProviderAction::Synchronize(saved.clone()));
        });
    }
    ProviderConfiguration {
        draft,
        preferences,
        runtime,
    }
}
