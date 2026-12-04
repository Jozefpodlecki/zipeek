const done = arguments[arguments.length - 1];
const deadline = performance.now() + 10000;
async function inspect() {
    try {
        const snapshot = await navigator.locks.query();
        if (snapshot.pending.some(lock => lock.name === 'zipeek-app-storage-gate')) {
            done(!document.querySelector('[data-database-state]'));
        } else if (performance.now() < deadline) {
            setTimeout(inspect, 20);
        } else {
            done(false);
        }
    } catch (error) {
        done(String(error));
    }
}
inspect();
