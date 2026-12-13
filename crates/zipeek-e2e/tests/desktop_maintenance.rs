use std::time::Duration;
use thirtyfour::By;
use thirtyfour::prelude::ElementQueryable;
use thirtyfour::prelude::Key;
use zipeek_e2e::{HarnessResult, ScenarioContext, SuiteKind, page_objects::WebDriverActions};

const NATIVE_FIXTURE: &str = r#"
const status = {phase:'idle',current:'0.1.0',version:null,notes:null,received:0,total:null,error:null,failure_stage:null,failure_kind:null,http_status:null,server_origin:null,ready:false};
const model = {id:'fixture-model',name:'Fixture model',slot:'ai',source:'https://huggingface.co/Qwen/Qwen3-ASR-0.6B',license:'Apache 2.0',license_url:'https://huggingface.co/Qwen/Qwen3-ASR-0.6B',hardware:'Fixture only',selected:false,status:{phase:'missing',received:0,total:1024,error:null}};
window.maintenanceFixture = {checks:0,downloads:0,installs:0,modelStarts:0,serviceStarts:0,serviceFailure:null,status,model};
window.__TAURI_OS_PLUGIN_INTERNALS__ = { platform: "windows" };
window.__TAURI__ = {
 event:{listen:async()=>()=>{}},
 core:{isTauri:()=>true,invoke:async(command,args)=>{
  const fixture = window.maintenanceFixture;
  if(command==='shutdown_status') return 'idle';
  if(command==='database_open') return {engine:'v2.0.0',native_engine:'v2.0.0',storage_compatibility:'v2.0.0',row_count:1};
  if(command==='database_query'||command==='history_rows'||command==='learning_query') return [];
  if(command==='service_status') {
   const failure = args.service==='speech' ? fixture.serviceFailure : null;
   return {service:args.service,label:args.service,phase:failure?'failed':'stopped',running:false,healthy:false,owned:false,pid:null,modelPath:null,message:failure?'Fixture startup failure':'Stopped',failure};
  }
  if(command==='start_service') {
   fixture.serviceStarts++;
   fixture.serviceFailure={kind:'start',details:'Fixture startup failure\nRecent service output: fixture diagnostic'};
   throw {kind:'process_failure',details:fixture.serviceFailure.details};
  }
  if(command==='update_status') return structuredClone(status);
  if(command==='model_overview') return {packs:[structuredClone(model)],selections:model.selected?{ai:model.name}:{},ai_resolution:model.selected?{state:"detected",path:"C:/models/fixture.gguf",origin:"managed"}:{state:"missing"}};
  if(command==='update_check'){fixture.checks++;Object.assign(status,{phase:'available',version:'0.2.0',notes:'Fixture release'});return;}
  if(command==='update_download'){fixture.downloads++;Object.assign(status,{phase:'downloading',received:256,total:1024});setTimeout(()=>Object.assign(status,{phase:'ready',received:1024,ready:true}),500);return;}
  if(command==='update_install'){fixture.installs++;Object.assign(status,{phase:'failed',error:'Fixture cleanup failed '+fixture.installs,failure_stage:'preparation',failure_kind:'other',ready:true});return;}
  if(command==='ai_probe') return {state:"reachable",models:["fixture-model"]};
  if(command==='model_download'){fixture.modelStarts++;Object.assign(model.status,{phase:'downloading',received:256});return;}
  if(command==='model_cancel'){Object.assign(model.status,{phase:'cancelled'});return;}
  if(command==='model_select'){model.selected=true;return;}
  throw {kind:'fixture_unhandled',details:command};
 }}
};
"#;

async fn no_native_controls(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.open_route("/settings?section=ai").await?;
    zipeek_e2e::e2e_ensure!(ctx.driver.find_all(By::Css("[data-model-downloads],[data-settings-tab-button='updates'],[data-app-update-notice]")).await?.is_empty());
    ctx.checkpoint("hosted-maintenance-controls-absent").await?;
    Ok(())
}

async fn native_controls(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.add_init_script(NATIVE_FIXTURE).await?;
    ctx.driver.refresh().await?;
    ctx.open_route("/settings?section=updates").await?;
    let updates = ctx.driver.query_single("[data-app-updates]").await?;
    zipeek_e2e::e2e_ensure!(
        updates.text().await?.contains("Installed version")
            && updates.text().await?.contains("0.1.0")
    );
    ctx.driver
        .query_single("[data-update-download]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-update-install]")
        .await?
        .click()
        .await?;
    ctx.driver.query_single("[data-app-updates]").await?;
    ctx.driver
        .query(By::Css("[data-app-updates] [role='alert']"))
        .with_text("Fixture cleanup failed")
        .first()
        .await?;
    let calls: Vec<u64> = ctx.driver.execute("return [maintenanceFixture.checks,maintenanceFixture.downloads,maintenanceFixture.installs]",vec![]).await?.convert()?;
    zipeek_e2e::e2e_ensure_eq!(calls, vec![1, 1, 1]);
    ctx.driver
        .query_single("[data-update-install]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query(By::Css("[data-app-updates] [role='alert']"))
        .with_text("Fixture cleanup failed 2")
        .first()
        .await?;
    let calls: Vec<u64> = ctx.driver.execute("return [maintenanceFixture.checks,maintenanceFixture.downloads,maintenanceFixture.installs]",vec![]).await?.convert()?;
    zipeek_e2e::e2e_ensure_eq!(calls, vec![1, 1, 2]);
    ctx.checkpoint("native-update-retry-after-cleanup-failure")
        .await?;
    ctx.driver
        .query_single("[data-settings-tab-button='ai']")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-ai-settings-subtab='models']")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-model-download='fixture-model']")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-model-cancel='fixture-model']")
        .await?
        .click()
        .await?;
    let resume = ctx
        .driver
        .query(By::Css(
            "[data-model-download='fixture-model'][aria-label='Resume download']",
        ))
        .first()
        .await?;
    resume.click().await?;
    ctx.driver
        .query_single("[data-model-cancel='fixture-model']")
        .await?;
    ctx.driver.execute("maintenanceFixture.model.status.phase='installed';maintenanceFixture.model.status.received=1024;",vec![]).await?;
    ctx.driver
        .query_single("[data-model-select='fixture-model']")
        .await?
        .click()
        .await?;
    ctx.driver
        .query(By::Css(
            "[data-model-pack='fixture-model'][data-model-selected='true']",
        ))
        .first()
        .await?;
    let starts: u64 = ctx
        .driver
        .execute("return maintenanceFixture.modelStarts", vec![])
        .await?
        .convert()?;
    zipeek_e2e::e2e_ensure_eq!(starts, 2);
    ctx.checkpoint("native-model-cancel-resume-select").await?;
    ctx.viewport().viewport(390, 844, true).await?;
    let model_fits: bool = ctx
        .driver
        .execute(
            include_str!(
                "../fixtures/browser_probes/desktop_maintenance/desktop_maintenance_probe_01.js"
            ),
            vec![],
        )
        .await?
        .convert()?;
    zipeek_e2e::e2e_ensure!(model_fits);
    ctx.checkpoint("native-model-mobile-width").await?;
    ctx.driver
        .execute("window.location.hash='#/docs';", vec![])
        .await?;
    ctx.driver.query_single("[data-app-update-notice]").await?;
    let notice_fits: bool = ctx
        .driver
        .execute(
            include_str!(
                "../fixtures/browser_probes/desktop_maintenance/desktop_maintenance_probe_02.js"
            ),
            vec![],
        )
        .await?
        .convert()?;
    zipeek_e2e::e2e_ensure!(notice_fits);
    ctx.checkpoint("native-update-mobile-notice").await?;
    ctx.driver
        .query(By::Css("[data-app-update-notice] button"))
        .with_text("Later")
        .first()
        .await?
        .send_keys(Key::Enter)
        .await?;
    ctx.driver
        .query(By::Css("[data-app-update-notice]"))
        .not_exists()
        .await?;
    ctx.checkpoint("native-update-later-preserves-page").await?;
    Ok(())
}

async fn native_service_start_failure(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.add_init_script(NATIVE_FIXTURE).await?;
    ctx.driver.refresh().await?;
    ctx.open_route("/settings?section=services").await?;
    let driver = &ctx.driver;
    driver
        .query_single("[data-service-start='speech']:not([disabled])")
        .await?
        .click()
        .await?;
    driver
        .query(By::Css("[data-component='app-toast']"))
        .with_text("Speech: failed to start")
        .first()
        .await?;
    driver
        .query(By::Css("[data-service-error='speech']"))
        .with_text("Fixture startup failure")
        .first()
        .await?;
    driver
        .query_single("[data-service-health='speech']:not([disabled])")
        .await?
        .click()
        .await?;
    driver
        .query(By::Css("[data-native-service='speech'] [role='status']"))
        .with_text("Failed to start")
        .first()
        .await?;
    driver
        .query(By::Css("[data-service-error='speech']"))
        .with_text("Fixture startup failure")
        .first()
        .await?;
    driver
        .query_single("[data-native-service='speech'] details summary")
        .await?
        .click()
        .await?;
    driver
        .query(By::Css("[data-native-service='speech'] pre"))
        .with_text("fixture diagnostic")
        .first()
        .await?;
    driver
        .query_single("[data-settings-tab-button='ai']")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-settings-tab-button='services']")
        .await?
        .click()
        .await?;
    driver
        .query(By::Css("[data-service-error='speech']"))
        .with_text("Fixture startup failure")
        .first()
        .await?;
    let starts: u64 = driver
        .execute("return maintenanceFixture.serviceStarts", vec![])
        .await?
        .convert()?;
    zipeek_e2e::e2e_ensure_eq!(starts, 1);
    ctx.checkpoint("native-service-start-failure-persisted")
        .await
}

async fn open_export_query(ctx: &ScenarioContext) -> HarnessResult<()> {
    ctx.open_route("/debug").await?;
    ctx.driver
        .query_single("[data-debug-tab='SQL terminal']")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[role=tab][aria-label=SQL]")
        .await?
        .click()
        .await?;
    let editor = ctx.driver.query_single("[data-debug-sql-input]").await?;
    editor.clear().await?;
    editor.send_keys("SELECT 'export-fixture' AS value").await?;
    ctx.driver
        .query_single("[data-debug-sql-run]")
        .await?
        .click()
        .await?;
    ctx.driver.query_single("[data-debug-sql-results]").await?;
    Ok(())
}

async fn browser_export_notifications(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.add_init_script(include_str!(
        "../fixtures/browser_probes/desktop_maintenance/desktop_maintenance_probe_03.js"
    ))
    .await?;
    ctx.driver.refresh().await?;
    open_export_query(&ctx).await?;
    for format in ["csv", "json"] {
        ctx.driver
            .query_single("[data-debug-sql-results] [data-debug-sql-export-menu]")
            .await?
            .click()
            .await?;
        ctx.driver
            .query_single(&format!(
                "[data-debug-sql-results] [data-debug-sql-export='{format}']"
            ))
            .await?
            .click()
            .await?;
        let notice = ctx
            .driver
            .query(By::Css("[data-component='app-toast']"))
            .with_text("Download requested")
            .first()
            .await?;
        let valid: bool = ctx.driver.execute_async(include_str!("../fixtures/browser_probes/desktop_maintenance/desktop_maintenance_notice_04.js"),vec![format.into()]).await?.convert()?;
        zipeek_e2e::e2e_ensure!(valid);
        zipeek_e2e::e2e_ensure!(
            notice
                .find_all(By::Css("[aria-label='Show exported file in folder']"))
                .await?
                .is_empty()
        );
        notice
            .find(By::Css("[aria-label='Dismiss notification']"))
            .await?
            .click()
            .await?;
        ctx.driver
            .query(By::Css("[data-component='app-toast']"))
            .not_exists()
            .await?;
    }
    ctx.driver
        .query_single("[data-debug-sql-results] [data-debug-sql-export-menu]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-debug-sql-results] [data-debug-sql-export='json']")
        .await?
        .click()
        .await?;
    let notice = ctx
        .driver
        .query(By::Css("[data-component='app-toast']"))
        .with_text("Download requested")
        .first()
        .await?;
    let dismiss = notice
        .find(By::Css("[aria-label='Dismiss notification']"))
        .await?;
    ctx.driver
        .execute("arguments[0].focus();", vec![dismiss.to_json()?])
        .await?;
    tokio::time::sleep(Duration::from_millis(4500)).await;
    zipeek_e2e::e2e_ensure!(notice.is_displayed().await?);
    ctx.driver
        .execute("document.activeElement.blur();", vec![])
        .await?;
    ctx.driver
        .query(By::Css("[data-component='app-toast']"))
        .not_exists()
        .await?;
    ctx.checkpoint("browser-export-format-and-notification-lifetime")
        .await
}

async fn native_exports_and_health(ctx: ScenarioContext) -> HarnessResult<()> {
    ctx.add_init_script(NATIVE_FIXTURE).await?;
    ctx.add_init_script(include_str!(
        "../fixtures/browser_probes/desktop_maintenance/desktop_maintenance_probe_05.js"
    ))
    .await?;
    ctx.driver.refresh().await?;
    open_export_query(&ctx).await?;
    ctx.driver
        .query_single("[data-debug-sql-results] [data-debug-sql-export-menu]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-debug-sql-results] [data-debug-sql-export='csv']")
        .await?
        .click()
        .await?;
    ctx.driver
        .query(By::Css("[data-component='app-toast']"))
        .with_text("Exporting CSV")
        .first()
        .await?;
    let notice = ctx
        .driver
        .query(By::Css("[data-component='app-toast']"))
        .with_text("CSV exported")
        .first()
        .await?;
    notice
        .find(By::Css("[aria-label='Show exported file in folder']"))
        .await?
        .click()
        .await?;
    let valid: bool = ctx
        .driver
        .execute(
            include_str!(
                "../fixtures/browser_probes/desktop_maintenance/desktop_maintenance_probe_06.js"
            ),
            vec![],
        )
        .await?
        .convert()?;
    zipeek_e2e::e2e_ensure!(valid);
    notice
        .find(By::Css("[aria-label='Dismiss notification']"))
        .await?
        .click()
        .await?;
    ctx.driver
        .query(By::Css("[data-component='app-toast']"))
        .not_exists()
        .await?;
    ctx.driver
        .execute("exportFixture.fail=true;", vec![])
        .await?;
    ctx.driver
        .query_single("[data-debug-sql-results] [data-debug-sql-export-menu]")
        .await?
        .click()
        .await?;
    ctx.driver
        .query_single("[data-debug-sql-results] [data-debug-sql-export='json']")
        .await?
        .click()
        .await?;
    let failure = ctx
        .driver
        .query(By::Css("[data-component='app-toast'][role=alert]"))
        .with_text("Fixture disk failure")
        .first()
        .await?;
    zipeek_e2e::e2e_ensure!(
        failure
            .find_all(By::Css("[aria-label='Show exported file in folder']"))
            .await?
            .is_empty()
    );
    failure
        .find(By::Css("[aria-label='Dismiss notification']"))
        .await?
        .click()
        .await?;
    ctx.open_route("/settings?section=services").await?;
    for (state, label) in [
        ("reachable", "Reachable"),
        ("timeout", "Timed out"),
        ("authentication_required", "Authentication required"),
        ("no_models", "Reachable, no models available"),
    ] {
        ctx.driver
            .execute(
                "exportFixture.health={state:arguments[0],models:['fixture-model']};",
                vec![state.into()],
            )
            .await?;
        ctx.driver
            .query_single("[aria-label='Check external server health']")
            .await?
            .click()
            .await?;
        ctx.driver
            .query(By::Css("[data-external-service] [role=status]"))
            .with_text(label)
            .first()
            .await?;
    }
    let external = ctx.driver.query_single("[data-external-service]").await?;
    let input = external.find(By::Css("input")).await?;
    input.clear().await?;
    input.send_keys("https://example.com/v1").await?;
    zipeek_e2e::e2e_ensure!(
        !external
            .find(By::Css("[aria-label='Check external server health']"))
            .await?
            .is_enabled()
            .await?
    );
    external.find(By::Css("[role=alert]")).await?;
    ctx.checkpoint("native-export-receipt-failure-and-health-states")
        .await
}

fn scenarios() -> Vec<zipeek_e2e::ScenarioCase> {
    vec![
        zipeek_e2e::ScenarioCase::new("maintenance_browser_absent", no_native_controls),
        zipeek_e2e::ScenarioCase::new("maintenance_native_controls", native_controls),
        zipeek_e2e::ScenarioCase::new("native_service_start_failure", native_service_start_failure),
        zipeek_e2e::ScenarioCase::new("browser_export_notifications", browser_export_notifications),
        zipeek_e2e::ScenarioCase::new("native_exports_and_health", native_exports_and_health),
    ]
}

#[tokio::test]
async fn desktop_maintenance_root() -> HarnessResult<()> {
    zipeek_e2e::run_cases(SuiteKind::Root, scenarios()).await
}

#[tokio::test]
async fn desktop_maintenance_pages() -> HarnessResult<()> {
    zipeek_e2e::run_cases(SuiteKind::Pages, scenarios()).await
}
