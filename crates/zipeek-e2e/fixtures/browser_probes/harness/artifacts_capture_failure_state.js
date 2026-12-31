
const root = document.querySelector('[data-image-vocabulary], [data-component="speaking-recorder"], [data-exercise="word-mosaics"]');
return JSON.stringify({
    url: location.href,
    component: root?.getAttribute('data-image-vocabulary') !== null && root?.hasAttribute('data-image-vocabulary') ? 'image-vocabulary' :
        root?.getAttribute('data-component') || root?.getAttribute('data-exercise') || null,
    phase: root?.getAttribute('data-recorder-phase') || null,
    text: (root?.innerText || '').slice(0, 1500),
    image: (() => {
        const node = root?.querySelector('img[alt="AI-generated visual vocabulary scene"]');
        return node ? {loaded: node.complete, width: node.naturalWidth} : null;
    })(),
    alerts: [...document.querySelectorAll('[role="alert"]')]
        .filter(node => node.getClientRects().length > 0 && getComputedStyle(node).visibility !== 'hidden')
        .map(node => node.innerText.slice(0, 500)),
});
