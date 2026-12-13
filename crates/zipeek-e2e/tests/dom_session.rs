use thirtyfour::{DesiredCapabilities, WebDriver};
use zipeek_e2e::{
    HarnessResult,
    harness::dom::DomSession,
    page_objects::{browse, browser},
};

#[tokio::test]
#[ignore = "Requires a runnable local Chrome and a compatible managed ChromeDriver"]
async fn shared_dom_operations_in_chrome() -> HarnessResult<()> {
    let driver = WebDriver::managed(DesiredCapabilities::chrome()).await?;
    let result = async {
        driver.goto("about:blank").await?;
        driver.script("document.body.innerHTML = '<input data-browse-query value=before><button data-action>Go</button>'; return true;", vec![]).await?;
        browse::set_search_query(&driver, "你好").await?;
        let typed = driver.script("return document.querySelector('[data-browse-query]').value;", vec![]).await?;
        if typed != "你好" { return Err(format!("Shared text entry returned {typed}").into()); }
        browser::navigate_hash(&driver, "/browse").await?;
        driver.click_css("[data-action]").await?;
        Ok(())
    }.await;
    let cleanup = driver.quit().await.map_err(Into::into);
    match (result, cleanup) {
        (Err(error), _) | (Ok(()), Err(error)) => Err(error),
        (Ok(()), Ok(())) => Ok(()),
    }
}
