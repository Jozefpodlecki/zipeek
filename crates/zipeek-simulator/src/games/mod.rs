mod outcomes;
mod strategy;

pub use zipeek_pedagogy::learning::games::*;
pub(crate) use strategy::simulate;

pub(crate) trait RandomDraws {
    fn range(&mut self, upper: u64) -> u64;
}

#[cfg(test)]
mod tests;
