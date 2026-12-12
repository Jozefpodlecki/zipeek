use crate::{
    AppRoute, HarnessResult, ScenarioContext,
    page_objects::{WebDriverActions, WebElementQueryActions, browse, word_sets},
};
use std::collections::BTreeSet;

pub const FAMILIAR_NOUNS: [&str; 12] = [
    "猫", "狗", "马", "牛", "羊", "鸟", "鱼", "水", "火", "山", "木", "人",
];

pub struct NamedWordSet {
    pub reference: String,
    pub headwords: Vec<String>,
}

pub async fn create_word_set(
    context: &ScenarioContext,
    name: &str,
    words: &[&str],
) -> HarnessResult<NamedWordSet> {
    let driver = &context.driver;
    context.open_route("/profile").await?;
    driver.click("#profile-tab-word-sets").await?;
    word_sets::create(driver, name).await?;
    let reference = driver
        .query_first_named(
            "[data-target-word-set][data-selected-word-set-id]:not([data-selected-word-set-id=''])",
            "Selected vocabulary fixture",
        )
        .await?
        .attr("data-selected-word-set-id")
        .await?
        .ok_or("Word Set reference unavailable")?;
    let mut ids = BTreeSet::new();
    for word in words {
        context
            .open(AppRoute::new("/browse")?.with_query("query", *word)?)
            .await?;
        let card = browse::word_card(driver, word).await?;
        let id = card
            .attr("data-browse-word-id")
            .await?
            .ok_or("Dictionary word has no identity")?;
        crate::e2e_ensure!(
            ids.insert(id),
            "Vocabulary fixture contains duplicate dictionary identities"
        );
        let save = browse::save_button(&card).await?;
        crate::e2e_ensure_eq!(save.attr("aria-pressed").await?.as_deref(), Some("false"));
        save.click().await?;
        card.query_single(browse::SAVE_ACTIVE).await?;
    }
    crate::e2e_ensure_eq!(
        ids.len(),
        words.len(),
        "Every named fixture word must resolve; do not substitute arbitrary vocabulary"
    );
    Ok(NamedWordSet {
        reference,
        headwords: words.iter().map(|word| (*word).to_owned()).collect(),
    })
}
