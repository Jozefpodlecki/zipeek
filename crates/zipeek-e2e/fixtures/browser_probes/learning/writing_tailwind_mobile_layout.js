const studio = document.querySelector('[data-component="hanzi-studio"]');
const layout = studio?.querySelector('[data-studio-writing-layout]');
const picker = studio?.querySelector('#studio-word-picker');
if (!studio || !layout || !picker) return false;
const [source, workspace] = layout.children;
const page = studio.querySelector('[data-component="write-hanzi-page"]');
const collapsed = page?.dataset.vocabularyOpen === 'false';
return studio.getBoundingClientRect().width < 760 &&
    source.getBoundingClientRect().bottom <= workspace.getBoundingClientRect().top + 1 &&
    (getComputedStyle(picker).display === 'none') === collapsed &&
    document.documentElement.scrollWidth <= window.innerWidth + 1;
