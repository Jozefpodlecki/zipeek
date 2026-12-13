const grid = document.querySelector('[data-settings-theme-grid]');
const cards = Array.from(grid?.querySelectorAll('[data-background-preset]') || []);
const bounds = grid?.getBoundingClientRect();
return {
    count: cards.length,
    columns: grid ? getComputedStyle(grid).gridTemplateColumns.trim().split(/\s+/).length : 0,
    contained: Boolean(bounds && cards.every(card => {
        const rect = card.getBoundingClientRect();
        return rect.width > 0 && rect.left >= bounds.left - 1 && rect.right <= bounds.right + 1;
    })),
};
