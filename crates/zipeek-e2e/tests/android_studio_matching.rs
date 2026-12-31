mod android_workflows;

use zipeek_e2e::{HarnessResult, harness::android::*};

#[tokio::test]
#[ignore = "Runs Hanzi Studio touch input on the selected Android development installation"]
async fn android_hanzi_studio() -> HarnessResult<()> {
    let mut harness = AndroidHarness::start(AndroidConfig::from_environment()?).await?;
    harness
        .run("hanzi-studio", |session| {
            Box::pin(android_workflows::studio(session))
        })
        .await?;
    harness.finish().await
}

#[tokio::test]
#[ignore = "Runs Matching with pinyin on the selected Android development installation"]
async fn android_matching_with_pinyin() -> HarnessResult<()> {
    let mut harness = AndroidHarness::start(AndroidConfig::from_environment()?).await?;
    harness
        .run("matching-with-pinyin", |session| {
            Box::pin(android_workflows::matching(session, true))
        })
        .await?;
    harness.finish().await
}

#[tokio::test]
#[ignore = "Runs Matching without pinyin on the selected Android development installation"]
async fn android_matching_without_pinyin() -> HarnessResult<()> {
    let mut harness = AndroidHarness::start(AndroidConfig::from_environment()?).await?;
    harness
        .run("matching-without-pinyin", |session| {
            Box::pin(android_workflows::matching(session, false))
        })
        .await?;
    harness.finish().await
}
