use std::error::Error as StdError;
use std::result::Result as StdResult;
mod pack;
mod paths;
mod unpack;

pub use pack::pack;
pub use unpack::unpack;

pub type Result<T> = StdResult<T, Box<dyn StdError + Send + Sync>>;
