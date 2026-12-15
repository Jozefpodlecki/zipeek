use std::error::Error as StdError;
use zipeek_web::run;

mod product;
fn main() -> Result<(), Box<dyn StdError>> {
    run(product::MANDARIN)
}
