use crate::e2e_ensure;
use crate::e2e_ensure_eq;
use std::collections::BTreeMap;

use thirtyfour::WebDriver;

use crate::{
    HarnessResult,
    page_objects::{WebDriverActions, WebElementQueryActions},
};

const INPUT: &str = "[data-debug-sql-input]";
const RUN: &str = "[data-debug-sql-run]";
const RESULTS: &str = "[data-debug-sql-results]";
const ERROR: &str = "[data-debug-sql-error]";

pub async fn open(driver: &WebDriver) -> HarnessResult<()> {
    driver.click("[data-debug-tab='SQL terminal']").await?;
    driver.click("[role=tab][aria-label=SQL]").await?;
    driver.query_single(INPUT).await?;
    Ok(())
}

async fn submit(driver: &WebDriver, sql: &str) -> HarnessResult<()> {
    driver.click("[role=tab][aria-label=SQL]").await?;
    let input = driver.query_single(INPUT).await?;
    input.clear().await?;
    input.send_keys(sql).await?;
    driver.click(RUN).await?;
    Ok(())
}

pub async fn assert_pagination(driver: &WebDriver) -> HarnessResult<()> {
    driver.click("[data-debug-table='categories']").await?;
    let preview = driver.query_single("[data-debug-table-preview]").await?;
    e2e_ensure_eq!(preview.find_all_css("tbody tr").await?.len(), 10);
    e2e_ensure!(
        !driver
            .query_single("[data-debug-sql-editor]")
            .await?
            .is_displayed()
            .await?
    );
    driver.click("[role=tab][aria-label=Structure]").await?;
    driver.query_single("[data-debug-table-structure]").await?;
    driver.query_single("[data-debug-table-ddl]").await?;
    e2e_ensure!(
        !driver
            .query_single("[data-debug-sql-editor]")
            .await?
            .is_displayed()
            .await?
    );
    driver.click("[role=tab][aria-label=Data]").await?;
    driver.query_single("[data-debug-table-list]").await?;
    let scroll_before = driver
        .execute(
            "const list = document.querySelector('[data-debug-table-list]');
             const row = list.querySelector('[data-debug-table=lexical_senses]');
             list.scrollTop += row.getBoundingClientRect().top - list.getBoundingClientRect().top - list.clientHeight / 2;
             return list.scrollTop;",
            vec![],
        )
        .await?
        .convert::<f64>()?;
    e2e_ensure!(scroll_before > 0.0, "Regression requires a scrolled table list");
    driver.click("[data-debug-table='lexical_senses']").await?;
    driver
        .query_single("[data-debug-table='lexical_senses'][aria-current='true']")
        .await?;
    let scroll_after = driver
        .execute(
            "return document.querySelector('[data-debug-table-list]').scrollTop;",
            vec![],
        )
        .await?
        .convert::<f64>()?;
    e2e_ensure!(
        (scroll_after - scroll_before).abs() <= 1.0,
        "Selecting a visible table must preserve the table explorer scroll position"
    );
    driver.click("[aria-label='Collapse tables']").await?;
    driver.click("[aria-label='Expand tables']").await?;
    submit(driver, "SELECT * FROM range(23)").await?;
    let result = driver.query_single(RESULTS).await?;
    e2e_ensure_eq!(result.find_all_css("tbody tr").await?.len(), 10);
    driver
        .click("[data-debug-sql-results] [aria-label='Last page']")
        .await?;
    let result = driver.query_single(RESULTS).await?;
    e2e_ensure_eq!(result.find_all_css("tbody tr").await?.len(), 3);
    driver.click("[role=tab][aria-label=Data]").await?;
    driver.click("[role=tab][aria-label=SQL]").await?;
    let result = driver.query_single(RESULTS).await?;
    e2e_ensure_eq!(result.find_all_css("tbody tr").await?.len(), 3);
    Ok(())
}

pub async fn select_one(driver: &WebDriver, sql: &str) -> HarnessResult<BTreeMap<String, String>> {
    submit(driver, sql).await?;
    let result = driver.query_single(RESULTS).await?;
    let headers = result.find_all_css("thead th").await?;
    let rows = result.find_all_css("tbody tr").await?;
    e2e_ensure_eq!(
        rows.len(),
        1,
        "SQL query must return exactly one row: {sql}"
    );
    let cells = rows[0].find_all_css("td").await?;
    e2e_ensure_eq!(
        headers.len(),
        cells.len(),
        "SQL result columns and values must align"
    );
    let mut values = BTreeMap::new();
    for (header, cell) in headers.iter().zip(cells) {
        let key = header.text().await?;
        e2e_ensure!(
            values.insert(key.clone(), cell.text().await?).is_none(),
            "Duplicate SQL result column {key}"
        );
    }
    Ok(values)
}

pub async fn rejected(driver: &WebDriver, sql: &str) -> HarnessResult<String> {
    submit(driver, sql).await?;
    let error = driver.query_single(ERROR).await?.text().await?;
    e2e_ensure!(
        !error.trim().is_empty(),
        "Rejected SQL needs actionable feedback"
    );
    e2e_ensure!(
        driver.find_all_css(RESULTS).await?.is_empty(),
        "Rejected SQL must not display stale successful rows"
    );
    Ok(error)
}
