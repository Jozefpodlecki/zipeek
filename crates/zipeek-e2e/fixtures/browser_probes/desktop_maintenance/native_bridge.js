(() => {
  const status = {
    phase: "idle",
    current: "0.1.0",
    version: null,
    notes: null,
    received: 0,
    total: null,
    error: null,
    failure_stage: null,
    failure_kind: null,
    http_status: null,
    server_origin: null,
    ready: false,
  };
  const model = {
    id: "fixture-model",
    name: "Fixture model",
    slot: "ai",
    source: "https://huggingface.co/Qwen/Qwen3-ASR-0.6B",
    license: "Apache 2.0",
    license_url: "https://huggingface.co/Qwen/Qwen3-ASR-0.6B",
    hardware: "Fixture only",
    selected: false,
    status: { phase: "missing", received: 0, total: 1024, error: null },
  };
  const resourceDefaults = {
    dictionary: { memory_mib: 4096, spill_mib: 4096, threads: 4 },
    personal: { memory_mib: 4096, spill_mib: 4096, threads: 2 },
    profile: false,
    trace: false,
    search_plan_mode: "normal",
  };
  const resourceMaximum = {
    memory_mib: 8192,
    spill_mib: 8192,
    threads: 16,
  };
  const resources = {
    saved: structuredClone(resourceDefaults),
    startup: structuredClone(resourceDefaults),
    defaults: resourceDefaults,
    limits: { dictionary: resourceMaximum, personal: resourceMaximum },
    environment_overrides: false,
    recovery_required: false,
  };

  window.maintenanceFixture = {
    resources,
    resourceSaves: 0,
    checks: 0,
    downloads: 0,
    installs: 0,
    modelStarts: 0,
    serviceStarts: 0,
    startupEnabled: sessionStorage.getItem("fixture.serviceStartup") === "true",
    startupSaveFailure: false,
    serviceFailure: null,
    serviceStatuses: {},
    serviceChecks: {},
    serviceCheckErrors: {},
    status,
    model,
  };

  function processFailure(details) {
    return { kind: "process_failure", details };
  }

  function serviceStatus(service, fixture) {
    fixture.serviceChecks[service] = (fixture.serviceChecks[service] || 0) + 1;
    if (fixture.serviceCheckErrors[service]) {
      throw processFailure(fixture.serviceCheckErrors[service]);
    }
    if (fixture.serviceStatuses[service]) {
      return structuredClone(fixture.serviceStatuses[service]);
    }
    const failure = service === "speech" ? fixture.serviceFailure : null;
    return {
      service,
      label: service,
      phase: failure ? "failed" : "stopped",
      running: false,
      healthy: false,
      owned: false,
      pid: null,
      modelPath: null,
      message: failure ? "Fixture startup failure" : "Stopped",
      failure,
    };
  }

  const handlers = {
    load() {},

    shutdown_status() {
      return "idle";
    },

    service_startup_enabled(_args, fixture) {
      return fixture.startupEnabled;
    },

    save_service_startup(args, fixture) {
      if (fixture.startupSaveFailure) {
        throw processFailure("Fixture startup preference save failed");
      }
      fixture.startupEnabled = args.enabled;
      sessionStorage.setItem("fixture.serviceStartup", String(args.enabled));
      return fixture.startupEnabled;
    },

    database_resource_settings() {
      return structuredClone(resources);
    },

    save_database_resource_settings(args, fixture) {
      fixture.resourceSaves++;
      resources.saved = structuredClone(args.settings);
      return structuredClone(resources);
    },

    database_open() {
      return {
        engine: "v2.0.0",
        native_engine: "v2.0.0",
        storage_compatibility: "v2.0.0",
        row_count: 1,
      };
    },

    database_cancel_dictionary_query() {},

    database_query(args) {
      return args.sql.includes("AS mismatches") ? [{ mismatches: 0 }] : [];
    },

    history_rows() {
      return [];
    },

    learning_query() {
      return [];
    },

    service_status(args, fixture) {
      return serviceStatus(args.service, fixture);
    },

    start_service(_args, fixture) {
      fixture.serviceStarts++;
      fixture.serviceFailure = {
        kind: "start",
        details: "Fixture startup failure\nRecent service output: fixture diagnostic",
      };
      throw processFailure(fixture.serviceFailure.details);
    },

    update_status() {
      return structuredClone(status);
    },

    model_overview() {
      return {
        packs: [structuredClone(model)],
        selections: model.selected ? { ai: model.name } : {},
        ai_resolution: model.selected
          ? { state: "detected", path: "C:/models/fixture.gguf", origin: "managed" }
          : { state: "missing" },
      };
    },

    update_check(_args, fixture) {
      fixture.checks++;
      Object.assign(status, {
        phase: "available",
        version: "0.2.0",
        notes: "Fixture release",
      });
    },

    update_download(_args, fixture) {
      fixture.downloads++;
      Object.assign(status, { phase: "downloading", received: 256, total: 1024 });
      setTimeout(() => {
        Object.assign(status, { phase: "ready", received: 1024, ready: true });
      }, 500);
    },

    update_install(_args, fixture) {
      fixture.installs++;
      Object.assign(status, {
        phase: "failed",
        error: `Fixture cleanup failed ${fixture.installs}`,
        failure_stage: "preparation",
        failure_kind: "other",
        ready: true,
      });
    },

    ai_probe() {
      return { state: "reachable", models: ["fixture-model"] };
    },

    model_download(_args, fixture) {
      fixture.modelStarts++;
      Object.assign(model.status, { phase: "downloading", received: 256 });
    },

    model_cancel() {
      Object.assign(model.status, { phase: "cancelled" });
    },

    model_select() {
      model.selected = true;
    },
  };

  window.__TAURI_OS_PLUGIN_INTERNALS__ = { platform: "windows" };
  window.__TAURI__ = {
    event: { listen: async () => () => {} },
    core: {
      isTauri: () => true,
      invoke: async (command, args) => {
        if (!Object.hasOwn(handlers, command)) {
          throw { kind: "fixture_unhandled", details: command };
        }
        return handlers[command](args, window.maintenanceFixture);
      },
    },
  };
})();
