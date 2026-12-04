const done = arguments[arguments.length - 1];
navigator.locks.request('zipeek-app-storage-gate', { mode: 'exclusive' }, () => {
    done(true);
    return new Promise(resolve => { window.releaseStorageGate = resolve; });
}).catch(error => done(String(error)));
