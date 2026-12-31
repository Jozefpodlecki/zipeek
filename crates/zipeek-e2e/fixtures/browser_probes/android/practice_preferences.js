return (async () => {
    const restore = arguments[0];
    const previous = arguments[1];
    const invoke = window.__TAURI_INTERNALS__.invoke;
    const snapshot = await invoke('preferences_read');
    const desired = {auto_continue_exercises: false, evidence_submission: 'on_completion'};
    const original = {};
    const changes = Object.entries(desired).map(([key, value]) => {
        original[key] = snapshot.preferences[key];
        return {path: [key], expected: restore ? value : snapshot.preferences[key], value: restore ? previous[key] : value};
    });
    const result = await invoke('preferences_update', {changes});
    if (result.error) throw new Error(result.error);
    return original;
})();
