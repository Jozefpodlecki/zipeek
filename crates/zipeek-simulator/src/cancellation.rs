use std::{cell::Cell, rc::Rc};

#[derive(Clone, Default)]
pub struct CancellationToken(Rc<Cell<bool>>);

impl CancellationToken {
    pub fn cancel(&self) {
        self.0.set(true);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.get()
    }

    pub fn ensure_not_cancelled(&self) -> Result<(), crate::ScenarioBuildError> {
        if self.is_cancelled() {
            Err(crate::ScenarioBuildError::Cancelled)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancelled_token_returns_typed_error_to_all_clones() {
        let token = CancellationToken::default();
        let other = token.clone();
        assert!(token.ensure_not_cancelled().is_ok());
        other.cancel();
        assert_eq!(
            token.ensure_not_cancelled(),
            Err(crate::ScenarioBuildError::Cancelled)
        );
    }
}
