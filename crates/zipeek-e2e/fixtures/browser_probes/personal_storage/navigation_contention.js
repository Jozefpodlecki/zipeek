const routes = arguments[0];
const cycles = arguments[1];
const done = arguments[arguments.length - 1];
const lockName = 'zipeek-personal-learning-v1';
const original = navigator.locks.request;
const probe = { routes: [], requests: [], failures: [] };
const captureFailures = () => {
    const text = document.body.innerText;
    for (const failure of ['Word Sets unavailable', 'Storage is busy']) {
        if (text.includes(failure) && !probe.failures.includes(failure)) {
            probe.failures.push(failure);
        }
    }
};
const observer = new MutationObserver(captureFailures);
observer.observe(document.body, {childList: true, subtree: true, characterData: true});
navigator.locks.request = function (name, ...args) {
    if (name === lockName) {
        const options = typeof args[0] === 'object' ? args[0] : {};
        probe.requests.push({mode: options.mode ?? 'exclusive', if_available: !!options.ifAvailable});
    }
    return original.call(this, name, ...args);
};
window.finishNavigationContention = () => {
    captureFailures();
    observer.disconnect();
    navigator.locks.request = original;
    return {requests: probe.requests, failures: probe.failures};
};
original.call(navigator.locks, lockName, {mode: 'exclusive'}, async () => {
    for (let cycle = 0; cycle < cycles; cycle++) {
        for (const route of routes) {
            const link = document.querySelector(`[data-navigation-link][href="#${route}"]`);
            if (!link) throw new Error(`Missing drawer link ${route}`);
            link.click();
            await new Promise(requestAnimationFrame);
            const current = location.hash.slice(1);
            if (current !== route) throw new Error(`Expected ${route}, reached ${current}`);
            probe.routes.push(current);
        }
    }
}).then(
    () => done({routes: probe.routes, error: null}),
    error => {
        window.finishNavigationContention();
        done({routes: probe.routes, error: String(error)});
    }
);
