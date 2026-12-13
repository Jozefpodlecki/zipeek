use zipeek_e2e::journeys::search_dictionary;
use zipeek_e2e::page_objects::home;
use zipeek_e2e::{Harness, HarnessResult, SuiteKind};

#[tokio::main]
async fn main() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    let result = harness
        .run("landing-brand", |context| async move {
            let brand = home::brand(&context.driver).await?;
            assert_eq!(brand.text().await?, "Zipeek");
            assert_eq!(brand.attr("href").await?.as_deref(), Some("#/"));
            Ok(())
        })
        .await;
    let search = harness
        .run("dictionary-search", |context| async move {
            search_dictionary(&context.driver, "你好", "你好").await
        })
        .await;
    let cleanup = harness.finish().await;
    result.and(search).and(cleanup)
}
