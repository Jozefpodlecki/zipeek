#[derive(Default)]
pub struct RequestState {
    translation: u64,
    copy: u64,
}

impl RequestState {
    pub fn invalidate(&mut self) {
        self.translation = self.translation.wrapping_add(1);
    }

    pub fn begin_translation(&mut self) -> u64 {
        self.invalidate();
        self.translation
    }

    pub fn begin_copy(&mut self) -> (u64, u64) {
        self.copy = self.copy.wrapping_add(1);
        (self.translation, self.copy)
    }

    pub fn accepts_translation(&self, ticket: u64) -> bool {
        self.translation == ticket
    }

    pub fn accepts_copy(&self, translation: u64, copy: u64) -> bool {
        self.accepts_translation(translation) && self.copy == copy
    }
}
