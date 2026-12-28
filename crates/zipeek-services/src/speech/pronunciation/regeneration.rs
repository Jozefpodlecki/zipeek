use super::*;

impl SpeechService {
    pub fn can_regenerate_mandarin(&self, text: &str, reading: Option<&str>) -> bool {
        self.mode != SpeechMode::Silent
            && PronunciationRequest::new(text, "zh-CN", reading)
                .and_then(|request| self.pronunciation_plan(&request).ok())
                .is_some_and(|plan| plan.first() == Some(PronunciationSource::Local))
    }

    pub fn regenerate_mandarin(
        &self,
        text: &str,
        reading: Option<&str>,
    ) -> Result<PronunciationPlayback, SpeechError> {
        let request = Rc::new(
            PronunciationRequest::new(text, "zh-CN", reading).ok_or(SpeechError::InvalidText)?,
        );
        if !self.can_regenerate_mandarin(text, reading) {
            return Err(SpeechError::NoProvider(NoSpeechProvider(
                SpeechOperation::Playback,
            )));
        }
        let (sender, completion) = oneshot::channel();
        let ticket = self.begin_pronunciation(Some(sender));
        let (abort, registration) = AbortHandle::new_pair();
        self.state.register_preparation(ticket, abort);
        let service = self.clone();
        spawn_local(async move {
            let result = Abortable::new(
                local_speech::regenerate_pronunciation(request.text()),
                registration,
            )
            .await;
            if !service.state.is_current(ticket) {
                return;
            }
            let result = match result {
                Ok(Ok(blob)) => match AudioClips::new(vec![blob]) {
                    Ok(clips) => {
                        let audio = PronunciationAudio::prepare(
                            PronunciationSource::Local,
                            clips,
                            PronunciationRequirement::Playback,
                            Vec::new(),
                        )
                        .await;
                        service.start_prepared(
                            PreparedPronunciation {
                                request,
                                payload: PronunciationPayload::Audio(audio),
                            },
                            PronunciationPlan::default(),
                            ticket,
                        )
                    }
                    Err(error) => Err(SpeechError::Local(error)),
                },
                Ok(Err(error)) => Err(SpeechError::Local(error)),
                Err(_) => Err(SpeechError::Cancelled),
            };
            if let Err(error) = result {
                service.state.complete_playback(ticket, Err(error));
            }
        });
        Ok(PronunciationPlayback { ticket, completion })
    }
}
