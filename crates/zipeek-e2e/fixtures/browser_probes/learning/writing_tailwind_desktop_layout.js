const studio = document.querySelector('[data-component="hanzi-studio"]');
const layout = studio?.querySelector('[data-studio-writing-layout]');
const picker = studio?.querySelector('#studio-word-picker');
const list = studio?.querySelector('#write-hanzi-suggestions');
if (!studio || !layout || !picker || !list) return false;
const [source, workspace] = layout.children;
return studio.getBoundingClientRect().width >= 760 &&
    source.getBoundingClientRect().right <= workspace.getBoundingClientRect().left + 1 &&
    Math.abs(source.getBoundingClientRect().top - workspace.getBoundingClientRect().top) <= 1 &&
    getComputedStyle(picker).display !== 'none' &&
    getComputedStyle(list).overflowY === 'auto' &&
    document.documentElement.scrollWidth <= window.innerWidth + 1;
