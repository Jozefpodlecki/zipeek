use thirtyfour::By;
use thirtyfour::prelude::ElementQueryable;
use zipeek_e2e::{
    Harness, HarnessResult, ScenarioContext, SuiteKind, page_objects::WebDriverActions,
};

const NATIVE_FIXTURE: &str = r#"
const status = {phase:'idle',current:'0.1.0',version:null,notes:null,received:0,total:null,error:null,ready:false};
const model = {id:'fixture-model',name:'Fixture model',slot:'ai',source:'https://huggingface.co/Qwen/Qwen3-ASR-0.6B',license:'Apache 2.0',license_url:'https://huggingface.co/Qwen/Qwen3-ASR-0.6B',hardware:'Fixture only',selected:false,status:{phase:'missing',received:0,total:1024,error:null}};
window.maintenanceFixture = {checks:0,downloads:0,installs:0,modelStarts:0,status,model};
window.__TAURI__ = {
 event:{listen:async()=>()=>{}},
 core:{isTauri:()=>true,invoke:async(command,args)=>{
  const fixture = window.maintenanceFixture;
  if(command==='shutdown_status') return 'idle';
  if(command==='database_open') return {engine:'v2.0.0',native_engine:'v2.0.0',storage_compatibility:'v2.0.0',row_count:1};
  if(command==='database_query'||command==='history_rows'||command==='learning_query') return [];
  if(command==='service_status') return {service:args.service,label:args.service,phase:'stopped',running:false,healthy:false,owned:false,pid:null,message:'Stopped'};
  if(command==='update_status') return structuredClone(status);
  if(command==='model_overview') return {packs:[structuredClone(model)],selections:model.selected?{ai:model.name}:{}};
  if(command==='update_check'){fixture.checks++;Object.assign(status,{phase:'available',version:'0.2.0',notes:'Fixture release'});return;}
  if(command==='update_download'){fixture.downloads++;Object.assign(status,{phase:'downloading',received:256,total:1024});setTimeout(()=>Object.assign(status,{phase:'ready',received:1024,ready:true}),500);return;}
  if(command==='update_install'){fixture.installs++;Object.assign(status,{phase:'failed',error:'Fixture cleanup failed',ready:true});return;}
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
    zipeek_e2e::e2e_ensure!(updates.text().await?.contains("Installed version: 0.1.0"));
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
    ctx.checkpoint("native-update-retry-after-cleanup-failure")
        .await?;
    ctx.driver
        .query_single("[data-settings-tab-button='ai']")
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
        .query(By::Css("[data-model-download='fixture-model']"))
        .with_text("Resume download")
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
        .query(By::Css("[data-model-select='fixture-model']"))
        .with_text("Selected")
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
    let model_fits: bool = ctx.driver.execute("const p=document.querySelector('[data-model-downloads]');const r=p.getBoundingClientRect();return p.scrollWidth<=p.clientWidth+1 && r.right<=innerWidth+1;",vec![]).await?.convert()?;
    zipeek_e2e::e2e_ensure!(model_fits);
    ctx.checkpoint("native-model-mobile-width").await?;
    ctx.driver
        .execute("window.location.hash='#/docs';", vec![])
        .await?;
    ctx.driver.query_single("[data-app-update-notice]").await?;
    let notice_fits: bool = ctx.driver.execute("const p=document.querySelector('[data-app-update-notice]');const r=p.getBoundingClientRect();const hit=document.elementFromPoint((r.left+r.right)/2,(r.top+r.bottom)/2);return r.left>=0 && r.right<=innerWidth+1 && r.top>=0 && r.bottom<=innerHeight+1 && hit!==null && p.contains(hit);",vec![]).await?.convert()?;
    zipeek_e2e::e2e_ensure!(notice_fits);
    ctx.checkpoint("native-update-mobile-notice").await?;
    ctx.driver
        .query(By::Css("[data-app-update-notice] button"))
        .with_text("Later")
        .first()
        .await?
        .send_keys(thirtyfour::prelude::Key::Enter)
        .await?;
    ctx.driver
        .query(By::Css("[data-app-update-notice]"))
        .not_exists()
        .await?;
    ctx.checkpoint("native-update-later-preserves-page").await?;
    Ok(())
}

#[tokio::test]
async fn desktop_update_and_model_controls() -> HarnessResult<()> {
    let kind = if std::env::var_os("ZIPEEK_E2E_MAINTENANCE_PAGES").is_some() {
        SuiteKind::Pages
    } else {
        SuiteKind::Root
    };
    let mut harness = Harness::start(kind).await?;
    let result = async {
        harness
            .run("maintenance_browser_absent", no_native_controls)
            .await?;
        harness
            .run("maintenance_native_controls", native_controls)
            .await
    }
    .await;
    result.and(harness.finish().await)
}
