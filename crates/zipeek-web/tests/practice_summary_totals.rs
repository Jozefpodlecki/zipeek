#[path = "../src/services/practice_session_store/assessment.rs"]
mod assessment;

mod services {
    pub(crate) mod practice_session_store {
        pub(crate) use crate::assessment::*;
    }
}

#[path = "../src/pages/practice/local_session/summary/totals.rs"]
mod totals;
