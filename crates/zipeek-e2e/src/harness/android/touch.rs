use super::AndroidSession;
use crate::HarnessResult;
use appium_client::commands::AppiumCommand;
use serde_json::{Value, json};

impl AndroidSession {
    pub async fn tap(&self, selector: &str) -> HarnessResult<()> {
        let point = self
            .client
            .execute(
                include_str!("../../../fixtures/browser_probes/android/touch_target.js"),
                vec![selector.into()],
            )
            .await
            .map_err(|error| format!("Android touch target: {error}"))?;
        let points: Vec<[f64; 2]> = serde_json::from_value(json!([point]))
            .map_err(|error| format!("Invalid touch coordinates: {error}"))?;
        self.touch_path(&points).await
    }

    pub async fn touch_path(&self, points: &[[f64; 2]]) -> HarnessResult<()> {
        if points.is_empty()
            || points.len() > 256
            || points
                .iter()
                .flatten()
                .any(|value| !value.is_finite() || *value < 0.0)
        {
            return Err("Invalid Android touch path".into());
        }
        let first = points[0];
        let mut actions = vec![
            json!({"type":"pointerMove","duration":0,"origin":"viewport","x":first[0].round() as i64,"y":first[1].round() as i64}),
            json!({"type":"pointerDown","button":0}),
        ];
        for point in &points[1..] {
            actions.push(json!({"type":"pointerMove","duration":20,"origin":"viewport","x":point[0].round() as i64,"y":point[1].round() as i64}));
        }
        actions.extend([
            json!({"type":"pause","duration":60}),
            json!({"type":"pointerUp","button":0}),
        ]);
        let payload = json!({"actions":[{"type":"pointer","id":"zipeek-touch","parameters":{"pointerType":"touch"},"actions":actions}]});
        let result = self
            .client
            .issue_cmd(AppiumCommand::Custom(
                "POST".parse().expect("fixed HTTP method"),
                "actions".into(),
                Some(payload),
            ))
            .await
            .map(|_: Value| ())
            .map_err(|error| format!("Android touch actions: {error}"));
        let released = self
            .client
            .issue_cmd(AppiumCommand::Custom(
                "DELETE".parse().expect("fixed HTTP method"),
                "actions".into(),
                None,
            ))
            .await;
        result?;
        released.map_err(|error| format!("Android release touch actions: {error}"))?;
        Ok(())
    }
}
