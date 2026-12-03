
window.__cloudUnpositionedVisible = false;
window.__cloudSpawnObserver = new MutationObserver(() => {
    for (const cloud of document.querySelectorAll('[data-cloud-tile]:not([data-cloud-ghost])')) {
        if (getComputedStyle(cloud).visibility === 'visible' &&
            !cloud.hasAttribute('data-cloud-velocity')) {
            window.__cloudUnpositionedVisible = true;
        }
    }
});
const controller = document.querySelector('[data-cloud-motion-controller]');
if (!controller) {
    window.__cloudSpawnObserver.disconnect();
    throw new Error('Cloud Match motion controller is missing');
}
window.__cloudSpawnObserver.observe(controller, {childList: true, subtree: true});
