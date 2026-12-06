const expected = arguments[0];
const done = arguments[arguments.length - 1];
const probe = window.__zipeekCleanupProbe;
const deadline = performance.now() + 45000;
(async () => {
    let lockReleased = false;
    try {
        while (performance.now() < deadline) {
            const locks = await navigator.locks.query();
            lockReleased = !locks.held.some(lock => lock.name === 'zipeek-personal-db-probe');
            if (probe.sessions.length >= expected && probe.sessions.every(session => session.terminated) && lockReleased) {
                break;
            }
            await new Promise(resolve => setTimeout(resolve, 100));
        }
        done({ sessions: probe.sessions, lockReleased });
    } catch (error) {
        done({ sessions: probe.sessions, lockReleased: false, error: String(error) });
    } finally {
        probe.restore();
    }
})();
