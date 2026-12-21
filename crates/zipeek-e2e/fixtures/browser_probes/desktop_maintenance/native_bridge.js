
const status = {phase:'idle',current:'0.1.0',version:null,notes:null,received:0,total:null,error:null,failure_stage:null,failure_kind:null,http_status:null,server_origin:null,ready:false};
const model = {id:'fixture-model',name:'Fixture model',slot:'ai',source:'https://huggingface.co/Qwen/Qwen3-ASR-0.6B',license:'Apache 2.0',license_url:'https://huggingface.co/Qwen/Qwen3-ASR-0.6B',hardware:'Fixture only',selected:false,status:{phase:'missing',received:0,total:1024,error:null}};
const resourceDefaults = {dictionary:{memory_mib:4096,spill_mib:4096,threads:4},personal:{memory_mib:4096,spill_mib:4096,threads:2},profile:false,trace:false,search_plan_mode:"normal"};
const resourceMaximum = {memory_mib:8192,spill_mib:8192,threads:16};
const resources = {saved:structuredClone(resourceDefaults),startup:structuredClone(resourceDefaults),defaults:resourceDefaults,limits:{dictionary:resourceMaximum,personal:resourceMaximum},environment_overrides:false,recovery_required:false};
window.maintenanceFixture = {resources,resourceSaves:0,checks:0,downloads:0,installs:0,modelStarts:0,serviceStarts:0,startupEnabled:sessionStorage.getItem('fixture.serviceStartup')==='true',startupSaveFailure:false,serviceFailure:null,serviceStatuses:{},serviceChecks:{},serviceCheckErrors:{},status,model};
window.__TAURI_OS_PLUGIN_INTERNALS__ = { platform: "windows" };
window.__TAURI__ = {
 event:{listen:async()=>()=>{}},
 core:{isTauri:()=>true,invoke:async(command,args)=>{
  const fixture = window.maintenanceFixture;
  if(command==='load') return;
  if(command==='shutdown_status') return 'idle';
  if(command==='service_startup_enabled') return fixture.startupEnabled;
  if(command==='save_service_startup') {
   if(fixture.startupSaveFailure) throw {kind:'process_failure',details:'Fixture startup preference save failed'};
   fixture.startupEnabled=args.enabled;
   sessionStorage.setItem('fixture.serviceStartup',String(args.enabled));
   return fixture.startupEnabled;
  }
  if(command==='database_resource_settings') return structuredClone(resources);
  if(command==='save_database_resource_settings') {fixture.resourceSaves++; resources.saved=structuredClone(args.settings); return structuredClone(resources);}
  if(command==='database_open') return {engine:'v2.0.0',native_engine:'v2.0.0',storage_compatibility:'v2.0.0',row_count:1};
  if(command==='database_cancel_dictionary_query') return;
  if(command==='database_query' && args.sql.includes('AS mismatches')) return [{mismatches:0}];
  if(command==='database_query'||command==='history_rows'||command==='learning_query') return [];
  if(command==='service_status') {
   fixture.serviceChecks[args.service]=(fixture.serviceChecks[args.service]||0)+1;
   if(fixture.serviceCheckErrors[args.service]) throw {kind:"process_failure",details:fixture.serviceCheckErrors[args.service]};
   if(fixture.serviceStatuses[args.service]) return structuredClone(fixture.serviceStatuses[args.service]);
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
