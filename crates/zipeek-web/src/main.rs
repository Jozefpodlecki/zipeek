use std::error::Error as StdError;
use zipeek_web::run;
fn main() -> Result<(), Box<dyn StdError>> {
    run()
}
