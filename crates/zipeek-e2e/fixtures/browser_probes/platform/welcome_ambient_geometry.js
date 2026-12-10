const field = document.querySelector('[data-welcome-ambient-hanzi]');
const panel = document.querySelector('[data-welcome-panel]');
if (!field || !panel || field.getAttribute('aria-hidden') !== 'true') return false;
const bounds = field.getBoundingClientRect();
const exclusion = panel.getBoundingClientRect();
const glyphs = Array.from(field.querySelectorAll('[data-ambient-glyph]'));
if (glyphs.length < 8 || glyphs.length > 48) return false;
if (new Set(glyphs.map(glyph => glyph.textContent)).size !== glyphs.length) return false;
if (new Set(glyphs.map(glyph => glyph.dataset.ambientRegion)).size !== 8) return false;
const points = glyphs.map(glyph => ({
    x: parseFloat(glyph.style.left),
    y: parseFloat(glyph.style.top),
}));
for (let i = 0; i < glyphs.length; i++) {
    const glyph = glyphs[i];
    const drift = Number.parseFloat(glyph.style.getPropertyValue('--glyph-drift'));
    if (glyph.dataset.ambientVariant !== 'fade' || glyph.children.length !== 0 ||
        Math.abs(drift) < 7.99 || Math.abs(drift) > 24) return false;
    const rect = glyph.getBoundingClientRect();
    if (rect.left < bounds.left - 1 || rect.right > bounds.right + 1 ||
        rect.top < bounds.top - 1 || rect.bottom > bounds.bottom + 1) return false;
    if (rect.left < exclusion.right && rect.right > exclusion.left &&
        rect.top < exclusion.bottom && rect.bottom > exclusion.top) return false;
    for (let j = 0; j < i; j++) {
        const dx = Math.abs(points[i].x - points[j].x);
        const dy = Math.abs(points[i].y - points[j].y);
        if (dx < 49.95 && dy < 63.95) return false;
        const other = glyphs[j].getBoundingClientRect();
        if (rect.left < other.right - 1 && rect.right > other.left + 1 &&
            rect.top < other.bottom - 1 && rect.bottom > other.top + 1) return false;
    }
}
return getComputedStyle(field).pointerEvents === 'none';
