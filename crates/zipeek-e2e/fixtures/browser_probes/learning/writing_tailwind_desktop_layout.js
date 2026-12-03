
const page = document.querySelector('[data-component="write-hanzi-page"]');
const finder = page?.querySelector('[aria-label="Choose vocabulary for writing"]');
const results = page?.querySelector('[aria-label="Available Chinese words"]');
if (!page || !finder || !results) return false;
const pageStyle = getComputedStyle(page);
return pageStyle.height !== '0px' && pageStyle.overflow === 'hidden' &&
    getComputedStyle(finder).display === 'flex' && getComputedStyle(results).overflowY === 'auto';
