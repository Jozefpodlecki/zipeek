const done = arguments[arguments.length - 1];
(async () => {
    const deadline = Date.now() + 8000;
    while (Date.now() < deadline) {
        const snapshot = await navigator.locks.query();
        const contenders = snapshot.pending.filter(lock =>
            lock.name === "zipeek-practice-session-repository"
        );
        if (contenders.length >= 2) {
            done(true);
            return;
        }
        await new Promise(resolve => setTimeout(resolve, 50));
    }
    done(false);
})().catch(() => done(false));
