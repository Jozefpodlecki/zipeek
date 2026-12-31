return (async () => {
    const selector = arguments[0];
    const element = document.querySelector(selector);
    if (!element || element.disabled) throw new Error(`Missing enabled touch target: ${selector}`);
    element.scrollIntoView({behavior: 'instant', block: 'center', inline: 'nearest'});
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    const bounds = element.getBoundingClientRect();
    const x = bounds.left + bounds.width / 2;
    const y = bounds.top + bounds.height / 2;
    const hit = document.elementFromPoint(x, y);
    if (!element.isConnected || !hit || !element.contains(hit)) {
        throw new Error(`Obscured Android touch target: ${selector}`);
    }
    return [x, y];
})();
