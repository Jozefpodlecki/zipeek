use crate::{
    HarnessResult,
    harness::dom::DomSession,
    page_objects::{browse, browser, database},
};

pub async fn search_dictionary(
    driver: &impl DomSession,
    query: &str,
    expected: &str,
) -> HarnessResult<()> {
    database::wait_ready(driver).await?;
    browser::navigate_hash(driver, "/browse").await?;
    browse::set_search_query(driver, query).await?;
    browse::wait_for_search_query(driver, query, Some(expected), 1).await?;
    Ok(())
}
