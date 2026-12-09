use super::MaterialAcquisitionError;
use crate::platform::database::queries::DbError;
use std::{fmt, rc::Rc};
use thiserror::Error;
use zipeek_services::ServiceError;

#[derive(Debug, Error)]
enum CoursesError {
    #[error(transparent)]
    Dictionary(#[from] DbError),
    #[error(transparent)]
    Acquisition(#[from] MaterialAcquisitionError),
    #[error(transparent)]
    Personal(#[from] ServiceError),
    #[error("Courses request revision exhausted")]
    RevisionExhausted,
}

#[derive(Clone, Debug)]
pub struct CoursesFailure(Rc<CoursesError>);

impl CoursesFailure {
    pub fn revision_exhausted() -> Self {
        Self(Rc::new(CoursesError::RevisionExhausted))
    }
}

impl PartialEq for CoursesFailure {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Display for CoursesFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl From<DbError> for CoursesFailure {
    fn from(error: DbError) -> Self {
        Self(Rc::new(error.into()))
    }
}

impl From<MaterialAcquisitionError> for CoursesFailure {
    fn from(error: MaterialAcquisitionError) -> Self {
        Self(Rc::new(error.into()))
    }
}

impl From<ServiceError> for CoursesFailure {
    fn from(error: ServiceError) -> Self {
        Self(Rc::new(error.into()))
    }
}
