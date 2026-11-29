use std::error::Error as StdError;
use std::env::args;

use zipeek_static_server::{parse_args, serve};

#[tokio::main]
async fn main() -> Result<(), Box<dyn StdError>> {
    let config = parse_args(args().skip(1))?;
    serve(config).await
}
