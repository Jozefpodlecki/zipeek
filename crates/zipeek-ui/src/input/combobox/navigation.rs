#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OptionDirection {
    Next,
    Previous,
}

pub fn wrapped_option(current: usize, count: usize, direction: OptionDirection) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let current = current % count;
    Some(match direction {
        OptionDirection::Next => {
            if current == count - 1 {
                0
            } else {
                current + 1
            }
        }
        OptionDirection::Previous => {
            if current == 0 {
                count - 1
            } else {
                current - 1
            }
        }
    })
}
