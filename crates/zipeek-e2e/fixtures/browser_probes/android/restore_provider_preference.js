return (async () => {
    const previous = arguments[0];
    const invoke = window.__TAURI_INTERNALS__.invoke;
    const snapshot = await invoke('preferences_read');
    const current = snapshot.preferences.ai_provider_preference;
    if (current.kind === previous.kind && (current.kind !== 'remote' ||
        (current.host.address === previous.host.address && current.host.port === previous.host.port))) {
        return true;
    }
    const result = await invoke('preferences_update', {changes: [{
        path: ['ai_provider_preference'],
        expected: {kind: 'remote', host: {address: '192.168.1.123', port: 8443}},
        value: previous
    }]});
    if (result.error) throw new Error(result.error);
    return true;
})();
