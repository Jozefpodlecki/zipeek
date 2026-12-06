const done = arguments[arguments.length - 1];
navigator.locks.request("zipeek-practice-session-repository", { mode: "exclusive" }, () =>
    new Promise(resolve => {
        window.releasePracticeMutationLock = resolve;
        done(true);
    })
).catch(() => done(false));
