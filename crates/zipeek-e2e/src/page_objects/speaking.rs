use crate::HarnessResult;
use crate::page_objects::WebDriverActions;
use thirtyfour::prelude::*;

pub const TARGET: &str = "[data-component='speaking-target']";
pub const CONTINUE: &str = "[data-practice-continue][data-exercise-kind=\"speaking\"]";

pub async fn instance_id(driver: &WebDriver) -> HarnessResult<String> {
    driver
        .query_named(TARGET, "Speaking - instance id")
        .await?
        .attr("data-exercise-instance")
        .await?
        .ok_or_else(|| "Speaking target is missing its exercise instance ID".into())
}
