use crate::{AppServices, RuntimeKind, ServiceError};
pub use zipeek_application::service_providers::PairedServiceIdentity;

#[derive(Clone, PartialEq)]
pub struct RemoteSpeechService(pub(crate) AppServices);

impl RemoteSpeechService {
    pub fn available(&self) -> bool {
        self.0.runtime() == RuntimeKind::Android
    }

    pub async fn pairing(&self) -> Result<Option<PairedServiceIdentity>, ServiceError> {
        if !self.available() {
            return Err(ServiceError::Unavailable);
        }
        Ok(self
            .0
            .native()?
            .invoke("remote_speech_pairing", &())
            .await?)
    }

    pub async fn import(&self) -> Result<PairedServiceIdentity, ServiceError> {
        if !self.available() {
            return Err(ServiceError::Unavailable);
        }
        Ok(self.0.native()?.invoke("remote_speech_import", &()).await?)
    }

    pub async fn disconnect(&self) -> Result<(), ServiceError> {
        if !self.available() {
            return Err(ServiceError::Unavailable);
        }
        Ok(self
            .0
            .native()?
            .invoke("remote_speech_disconnect", &())
            .await?)
    }
}
