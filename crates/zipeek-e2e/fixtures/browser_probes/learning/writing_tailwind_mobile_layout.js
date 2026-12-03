
const page = document.querySelector('[data-component="write-hanzi-page"]');
const results = page?.querySelector('[aria-label="Available Chinese words"]');
return Boolean(page && results && getComputedStyle(page).overflow !== 'hidden' &&
    getComputedStyle(results).overflowY === 'auto');
