use zipeek_services::hanzi::GlyphReference;
use std::rc::Rc;
use yew::Reducible;

#[derive(Clone, Copy, PartialEq)]
pub struct Playback {
    pub index: usize,
    pub epoch: u64,
    sequential: bool,
}

#[derive(Clone, PartialEq)]
pub struct PreviewState {
    pub characters: Vec<char>,
    pub references: Vec<Option<Result<GlyphReference, String>>>,
    pub active: Option<Playback>,
    epoch: u64,
}

pub enum PreviewAction {
    Reset(Vec<char>),
    Loaded(usize, Result<GlyphReference, String>),
    Play(usize),
    PlayAll,
    Finished(u64),
    Stop,
}

impl PreviewState {
    pub fn new(characters: Vec<char>) -> Self {
        Self {
            references: vec![None; characters.len()],
            characters,
            active: None,
            epoch: 0,
        }
    }

    pub fn ready(&self) -> bool {
        self.references.iter().all(Option::is_some) && self.next_available(0).is_some()
    }

    fn next_available(&self, start: usize) -> Option<usize> {
        self.references
            .iter()
            .enumerate()
            .skip(start)
            .find_map(|(index, value)| matches!(value, Some(Ok(_))).then_some(index))
    }

    fn play(&mut self, index: usize, sequential: bool) {
        if matches!(self.references.get(index), Some(Some(Ok(_)))) {
            self.epoch = self.epoch.wrapping_add(1);
            self.active = Some(Playback {
                index,
                epoch: self.epoch,
                sequential,
            });
        }
    }
}

impl Reducible for PreviewState {
    type Action = PreviewAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            PreviewAction::Reset(characters) => {
                next = Self::new(characters);
                next.epoch = self.epoch.wrapping_add(1);
            }
            PreviewAction::Loaded(index, result) => {
                if let Some(slot) = next.references.get_mut(index) {
                    *slot = Some(result);
                }
            }
            PreviewAction::Play(index) => next.play(index, false),
            PreviewAction::PlayAll => {
                if next.ready() {
                    if let Some(index) = next.next_available(0) {
                        next.play(index, true);
                    }
                }
            }
            PreviewAction::Finished(epoch) => {
                if let Some(active) = next.active.filter(|active| active.epoch == epoch) {
                    next.active = None;
                    if active.sequential {
                        if let Some(index) = next.next_available(active.index + 1) {
                            next.play(index, true);
                        }
                    }
                }
            }
            PreviewAction::Stop => next.active = None,
        }
        Rc::new(next)
    }
}
