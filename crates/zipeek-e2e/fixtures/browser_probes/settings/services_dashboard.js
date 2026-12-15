(() => {
    const fixture = window.maintenanceFixture;
    fixture.serviceStatuses.ai = {
        service: 'ai', label: 'Language AI', phase: 'running', running: true,
        healthy: true, owned: true, pid: 43160, modelPath: 'C:/models/fixture.gguf',
        message: 'Ready', failure: null, acquisitionError: null,
        executable: 'C:/zipeek/zipeek-ai-server.exe',
        health: {
            identity: {
                application: 'zipeek', kind: 'ai', version: '0.1.0', protocol_version: 2,
                instance_id: '1215239e-294f-4413-ad95-c30ee88f7b7f', process_id: 43160,
                started_at_unix_ms: Date.now() - 60000
            },
            status: 'ok', backend: 'mistral.rs',
            ownership: {state: 'managed', owner_id: '66712797-50be-4d1e-9a27-7c3067c74a2d'}
        }
    };
    fixture.serviceStatuses.image = {
        service: 'image', label: 'Image generation', phase: 'external', running: true,
        healthy: true, owned: false, pid: null, modelPath: null, message: 'External listener',
        failure: null, health: null, acquisitionError: null, executable: null
    };
    Object.defineProperty(navigator, 'clipboard', {
        configurable: true,
        value: {writeText: async text => { fixture.copiedDiagnostics = text; }}
    });
})();
