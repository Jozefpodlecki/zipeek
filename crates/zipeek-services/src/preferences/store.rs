use std::{
    cell::{Cell, RefCell},
    fmt,
    rc::Rc,
};
use wasm_bindgen_futures::spawn_local;

use serde::Serialize;
use web_sys::Storage;
use zipeek_application::{
    notifications::{Notifications, Subscription},
    preferences::*,
};
use zipeek_browser::storage::*;

use super::PreferencesError;
use crate::{
    AppServices,
    tauri::{EventSubscription, TauriClient, TauriEvents},
};

struct NativePreferenceClient {
    client: Rc<TauriClient>,
    snapshot: RefCell<Option<PreferenceSnapshot>>,
    failure: RefCell<Option<String>>,
    subscription: RefCell<Option<EventSubscription>>,
    changed: Notifications,
    observed: Cell<u64>,
    requests: Cell<u64>,
}

#[derive(Clone)]
pub struct PreferencesStore {
    storage: Storage,
    generation: Option<StorageGeneration>,
    native: Option<Rc<NativePreferenceClient>>,
    changed: Notifications,
}

impl fmt::Debug for PreferencesStore {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PreferencesStore")
            .field("native", &self.native.is_some())
            .finish_non_exhaustive()
    }
}

impl PartialEq for PreferencesStore {
    fn eq(&self, other: &Self) -> bool {
        self.storage == other.storage
            && self.generation == other.generation
            && self.changed == other.changed
    }
}

impl NativePreferenceClient {
    fn accept(&self, snapshot: PreferenceSnapshot) {
        if snapshot.revision < self.observed.get() {
            return;
        }
        let mut current = self.snapshot.borrow_mut();
        if current
            .as_ref()
            .is_some_and(|current| current.revision > snapshot.revision)
        {
            return;
        }
        let changed = current
            .as_ref()
            .is_none_or(|current| current.preferences != snapshot.preferences);
        *current = Some(snapshot);
        drop(current);
        self.failure.borrow_mut().take();
        if changed {
            self.changed.publish();
        }
    }

    async fn refresh(&self) -> Result<(), PreferencesError> {
        let request = self.requests.get().wrapping_add(1);
        self.requests.set(request);
        match self
            .client
            .invoke::<_, PreferenceSnapshot>("preferences_read", &())
            .await
        {
            Ok(snapshot) => {
                self.accept(snapshot);
                Ok(())
            }
            Err(error) => {
                if self.requests.get() != request {
                    return Ok(());
                }
                *self.failure.borrow_mut() = Some(error.to_string());
                self.changed.publish();
                Err(error.into())
            }
        }
    }

    async fn synchronize(&self) -> Result<(), PreferencesError> {
        loop {
            self.refresh().await?;
            if self
                .snapshot
                .borrow()
                .as_ref()
                .is_some_and(|snapshot| snapshot.revision >= self.observed.get())
            {
                return Ok(());
            }
        }
    }
}

impl PreferencesStore {
    fn browser(storage: &Storage, generation: Option<StorageGeneration>) -> Self {
        Self {
            storage: storage.clone(),
            generation,
            native: None,
            changed: Notifications::default(),
        }
    }

    pub async fn connect(
        storage: &Storage,
        generation: Option<StorageGeneration>,
        services: &AppServices,
    ) -> Result<Self, PreferencesError> {
        let mut store = Self::browser(storage, generation);
        if services.runtime().uses_native_database() {
            let native = Rc::new(NativePreferenceClient {
                client: services.native()?,
                snapshot: RefCell::new(None),
                failure: RefCell::new(None),
                subscription: RefCell::new(None),
                changed: store.changed.clone(),
                observed: Cell::new(0),
                requests: Cell::new(0),
            });
            let weak = Rc::downgrade(&native);
            let subscription = TauriEvents::new(&native.client)?
                .listen::<u64, _>("zipeek-preferences-changed", move |event| {
                    if let Some(native) = weak.upgrade() {
                        match event {
                            Ok(revision) => {
                                native.observed.set(native.observed.get().max(revision));
                                let stale = native
                                    .snapshot
                                    .borrow()
                                    .as_ref()
                                    .is_none_or(|snapshot| revision > snapshot.revision);
                                if stale {
                                    spawn_local(async move {
                                        if let Err(error) = native.synchronize().await {
                                            log::error!(
                                                "Cannot synchronize native preferences: {error}"
                                            );
                                        }
                                    });
                                }
                            }
                            Err(error) => {
                                *native.failure.borrow_mut() = Some(error.to_string());
                                native.changed.publish();
                            }
                        }
                    }
                })
                .await?;
            *native.subscription.borrow_mut() = Some(subscription);
            native.synchronize().await?;
            store.native = Some(native);
        }
        Ok(store)
    }

    pub fn subscribe(&self, listener: impl Fn() + 'static) -> Subscription {
        self.changed.subscribe(listener)
    }

    pub fn observe_browser_change(&self) {
        if self.native.is_none() {
            self.changed.publish();
        }
    }

    pub fn read(&self) -> Preferences {
        match self.read_checked() {
            Ok(preferences) => preferences,
            Err(error) => {
                log::error!("Cannot read preferences: {error}");
                self.native
                    .as_ref()
                    .and_then(|native| {
                        native
                            .snapshot
                            .borrow()
                            .as_ref()
                            .map(|snapshot| snapshot.preferences.clone())
                    })
                    .unwrap_or_default()
            }
        }
    }

    pub fn read_checked(&self) -> Result<Preferences, PreferencesError> {
        self.ensure_current()?;
        if let Some(native) = &self.native {
            return native
                .snapshot
                .borrow()
                .as_ref()
                .map(|snapshot| snapshot.preferences.clone())
                .ok_or_else(|| {
                    PreferencesError::Unavailable("Native preferences have not loaded".into())
                });
        }
        match self.storage.get_item(KEY).map_err(PreferencesError::Read)? {
            Some(raw) => Preferences::parse(&raw).map_err(PreferencesError::Invalid),
            None => Ok(Preferences::default()),
        }
    }

    pub async fn ensure_initialized(&self) -> Result<(), PreferencesError> {
        self.update(|_| {}).await
    }

    pub async fn update(
        &self,
        change: impl FnOnce(&mut Preferences),
    ) -> Result<(), PreferencesError> {
        if let Some(native) = &self.native {
            let before = self.read_checked()?;
            let mut after = before.clone();
            change(&mut after);
            let changes =
                preference_changes(&before, &after).map_err(PreferencesError::Serialize)?;
            #[derive(Serialize)]
            struct Mutation {
                changes: Vec<PreferenceChange>,
            }
            let result = native
                .client
                .invoke::<_, PreferenceCommit>("preferences_update", &Mutation { changes })
                .await;
            let commit = match result {
                Ok(commit) => commit,
                Err(error) => {
                    if let Err(refresh_error) = native.refresh().await {
                        log::error!("Cannot reconcile failed preference mutation: {refresh_error}");
                    }
                    return Err(error.into());
                }
            };
            native.accept(commit.snapshot);
            if native
                .snapshot
                .borrow()
                .as_ref()
                .is_none_or(|snapshot| snapshot.revision < native.observed.get())
            {
                native.synchronize().await?;
            }
            if let Some(error) = commit.error {
                native.changed.publish();
                return Err(PreferencesError::Unavailable(error));
            }
            return Ok(());
        }
        self.ensure_current()?;
        let window = web_sys::window()
            .ok_or_else(|| PreferencesError::Unavailable("Window unavailable".into()))?;
        let locks = LockManager::from_navigator(&window.navigator())
            .map(BrowserLockService::new)
            .map_err(|error| PreferencesError::Unavailable(error.to_string()))?;
        let store = self.clone();
        let before = self.read_checked()?;
        let mut after = before.clone();
        change(&mut after);
        let changes = preference_changes(&before, &after).map_err(PreferencesError::Serialize)?;
        locks
            .exclusive("zipeek-preferences", move || async move {
                let current = store.read_checked()?;
                let updated = apply_preference_changes(&current, &changes)
                    .map_err(PreferencesError::Policy)?;
                store.write(&updated)
            })
            .await?;
        self.changed.publish();
        Ok(())
    }

    pub fn recording_enabled(&self) -> Result<bool, PreferencesError> {
        Ok(self.read_checked()?.learning_history_enabled)
    }

    pub async fn set_recording_enabled(&self, enabled: bool) -> Result<(), PreferencesError> {
        self.update(|settings| settings.learning_history_enabled = enabled)
            .await
    }

    pub fn ensure_current(&self) -> Result<(), PreferencesError> {
        if let Some(generation) = &self.generation {
            generation.ensure_current()?;
        }
        if let Some(native) = &self.native
            && let Some(failure) = native.failure.borrow().as_ref()
        {
            return Err(PreferencesError::Unavailable(failure.clone()));
        }
        Ok(())
    }

    fn write(&self, settings: &Preferences) -> Result<(), PreferencesError> {
        self.ensure_current()?;
        let json = serde_json::to_string(settings).map_err(PreferencesError::Serialize)?;
        self.storage
            .set_item(KEY, &json)
            .map_err(PreferencesError::Write)
    }
}
