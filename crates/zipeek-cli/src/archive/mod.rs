use std::error::Error as StdError;
use std::result::Result as StdResult;
mod error;
mod pack;
mod paths;
mod unpack;

pub use pack::pack;
pub use unpack::unpack;

pub type Result<T> = StdResult<T, Box<dyn StdError + Send + Sync>>;

#[cfg(test)]
pub(crate) mod test_support;
