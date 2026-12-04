const original = navigator.locks.query.bind(navigator.locks);
window.progressSnapshotPaused = false;
navigator.locks.query = async function () {
    const snapshot = await original();
    window.progressSnapshotPaused = true;
    await new Promise(resolve => { window.resumeProgressSnapshot = resolve; });
    return snapshot;
};
