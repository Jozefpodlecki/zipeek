use zipeek_ai_core::GenerationEvent;

#[derive(Default)]
pub(super) struct ReasoningSplitter {
    reasoning: bool,
    pending: String,
}

impl ReasoningSplitter {
    pub(super) fn push(&mut self, chunk: &str) -> Vec<GenerationEvent> {
        self.pending.push_str(chunk);
        let mut events = Vec::new();
        loop {
            let marker = if self.reasoning {
                "</think>"
            } else {
                "<think>"
            };
            if let Some(index) = self.pending.find(marker) {
                self.emit(index, &mut events);
                self.pending.drain(..marker.len());
                self.reasoning = !self.reasoning;
                continue;
            }
            let retained = (1..marker.len())
                .rev()
                .find(|&size| self.pending.ends_with(&marker[..size]))
                .unwrap_or(0);
            let ready = self.pending.len() - retained;
            self.emit(ready, &mut events);
            break;
        }
        events
    }

    pub(super) fn finish(mut self) -> Result<Vec<GenerationEvent>, &'static str> {
        if self.reasoning {
            return Err("model ended inside an unfinished reasoning block");
        }
        let mut events = Vec::new();
        let size = self.pending.len();
        self.emit(size, &mut events);
        Ok(events)
    }

    fn emit(&mut self, length: usize, events: &mut Vec<GenerationEvent>) {
        if length == 0 {
            return;
        }
        let text: String = self.pending.drain(..length).collect();
        if self.reasoning {
            events.push(GenerationEvent::Reasoning(text));
        } else {
            events.push(GenerationEvent::Content(text));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_tags_across_utf8_token_boundaries() {
        let mut splitter = ReasoningSplitter::default();
        let mut events = Vec::new();
        for chunk in ["<th", "ink>分析", "过程</thi", "nk>你好"] {
            events.extend(splitter.push(chunk));
        }
        events.extend(splitter.finish().unwrap());
        assert_eq!(
            events,
            vec![
                GenerationEvent::Reasoning("分析".into()),
                GenerationEvent::Reasoning("过程".into()),
                GenerationEvent::Content("你好".into()),
            ]
        );
    }

    #[test]
    fn preserves_plain_text_and_partial_marker() {
        let mut splitter = ReasoningSplitter::default();
        let mut events = splitter.push("hello <thi");
        events.extend(splitter.finish().unwrap());
        assert_eq!(
            events,
            vec![
                GenerationEvent::Content("hello ".into()),
                GenerationEvent::Content("<thi".into()),
            ]
        );
    }

    #[test]
    fn rejects_unfinished_reasoning() {
        let mut splitter = ReasoningSplitter::default();
        splitter.push("<think>not finished");
        assert!(splitter.finish().is_err());
    }
}
