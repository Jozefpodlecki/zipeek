const done = arguments[arguments.length - 1];
window.navigationContention = { failures: [], requests: [], routes: 0 };
const probe = window.navigationContention;
const observer = new MutationObserver(() => {
    const text = document.body.innerText;
    if (text.includes('Word Sets unavailable') || text.includes('Storage is busy')) probe.failures.push(text);
});
observer.observe(document.body, {childList: true, subtree: true, characterData: true});
const request = navigator.locks.request.bind(navigator.locks);
navigator.locks.request = (name, options, callback) => {
    if (name === 'zipeek-personal-learning-v1') probe.requests.push({mode: options.mode, ifAvailable: !!options.ifAvailable});
    return request(name, options, callback);
};
request('zipeek-personal-learning-v1', {mode: 'exclusive'}, () => {
    done(true);
    return new Promise(resolve => { window.releaseHistoryContention = resolve; });
}).catch(error => { probe.failures.push(String(error)); done(false); });
window.rapidDrawerNavigation = async () => {
    for (let cycle = 0; cycle < 5; cycle++) {
        for (const route of ['/browse', '/stats', '/courses', '/profile', '/settings', '/practice']) {
            const link = document.querySelector(`[data-navigation-link][href="#${route}"]`);
            if (!link) throw new Error(`Missing drawer link ${route}`);
            link.click();
            probe.routes++;
            await new Promise(requestAnimationFrame);
        }
    }
    observer.disconnect();
    return probe.routes;
};
