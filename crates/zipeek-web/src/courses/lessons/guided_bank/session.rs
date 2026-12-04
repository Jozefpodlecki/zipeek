use super::model::GuidedCourse;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuidedSession {
    pub index: usize,
    pub selected: Vec<usize>,
    pub checked: bool,
    pub correct: usize,
    pub course: GuidedCourse,
}

impl Default for GuidedSession {
    fn default() -> Self {
        Self {
            index: 0,
            selected: Vec::new(),
            checked: false,
            correct: 0,
            course: GuidedCourse::Intro,
        }
    }
}

impl GuidedSession {
    pub fn for_course(course: GuidedCourse) -> Self {
        Self {
            course,
            ..Self::default()
        }
    }

    pub fn finished(&self) -> bool {
        self.index >= self.course.activities().len()
    }

    pub fn select(&mut self, id: usize) {
        if self.finished() || self.checked {
            return;
        }
        if id < self.course.activities()[self.index].bank.len() && !self.selected.contains(&id) {
            self.selected.push(id);
        }
    }

    pub fn remove(&mut self, position: usize) {
        if !self.checked && position < self.selected.len() {
            self.selected.remove(position);
        }
    }

    pub fn undo(&mut self) {
        if !self.checked {
            self.selected.pop();
        }
    }

    pub fn reset_selection(&mut self) {
        if !self.checked {
            self.selected.clear();
        }
    }

    pub fn check(&mut self) {
        if !self.finished() && !self.checked && !self.selected.is_empty() {
            self.checked = true;
            if self.course.activities()[self.index].accepts(&self.selected) {
                self.correct += 1;
            }
        }
    }

    pub fn advance(&mut self) {
        if self.checked && !self.finished() {
            self.index += 1;
            self.checked = false;
            self.selected.clear();
        }
    }
}
