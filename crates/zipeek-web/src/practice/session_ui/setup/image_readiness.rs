use zipeek_services::image::ImageService;

use std::{cell::Cell, rc::Rc};

use futures::future::{AbortHandle, Abortable};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::platform::service_management::use_required_service;
use zipeek_local_tls::service::ServiceKind;
use crate::platform::service_management::ServiceAvailability;
use crate::platform::service_management::with_timeout;
use zipeek_services::image_generation;
use zipeek_services::process::ServiceStatus;

#[derive(Clone, PartialEq)]
struct ProbeKey {
    needed: bool,
    endpoint: String,
    availability: ServiceAvailability,
    status: Option<ServiceStatus>,
    busy: bool,
    revision: u64,
}

#[hook]
pub fn use_image_readiness(
    needed: bool,
    endpoint: String,
    image: ImageService,
) -> (ServiceAvailability, Callback<MouseEvent>) {
    let service = use_required_service(ServiceKind::Image, needed);
    let revision = use_state_eq(|| 0_u64);
    let snapshot = use_state_eq(|| None::<(ProbeKey, ServiceAvailability)>);
    let key = ProbeKey {
        needed,
        endpoint,
        availability: service.availability,
        status: service.status,
        busy: service.busy,
        revision: *revision,
    };
    {
        let snapshot = snapshot.clone();
        let image = image.clone();
        use_effect_with(key.clone(), move |key| {
            let active = Rc::new(Cell::new(true));
            let (abort, registration) = AbortHandle::new_pair();
            if key.needed {
                let key = key.clone();
                let active = active.clone();
                spawn_local(async move {
                    let _ = Abortable::new(
                        async {
                            let result =
                                with_timeout(image_generation::check_health(&image, &key.endpoint))
                                    .await;
                            if active.get() {
                                let availability = match result {
                                    Ok(_) => ServiceAvailability::Available,
                                    Err(error) => ServiceAvailability::Failed(error),
                                };
                                snapshot.set(Some((key, availability)));
                            }
                        },
                        registration,
                    )
                    .await;
                });
            } else {
                snapshot.set(None);
            }
            move || {
                active.set(false);
                abort.abort();
            }
        });
    }
    let availability = if !needed {
        ServiceAvailability::Available
    } else {
        snapshot
            .as_ref()
            .filter(|(checked, _)| checked == &key)
            .map(|(_, availability)| availability.clone())
            .unwrap_or(ServiceAvailability::Checking)
    };
    let on_retry = Callback::from(move |_: MouseEvent| revision.set((*revision).wrapping_add(1)));
    (availability, on_retry)
}
