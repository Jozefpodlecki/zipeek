const field = document.querySelector('[data-practice-ambient-vocabulary]');
const panel = document.querySelector('[data-component="local-practice-session-page"]');
if (!field || !panel) return false;
const bounds = field.getBoundingClientRect();
const exclusion = panel.getBoundingClientRect();
const glyphs = Array.from(field.querySelectorAll('[data-ambient-glyph]'));
return glyphs.length > 0 && glyphs.length <= 16 &&
    new Set(glyphs.map(glyph => glyph.textContent)).size === glyphs.length && glyphs.every(glyph => {
    const rect = glyph.getBoundingClientRect();
    return rect.left >= bounds.left - 1 && rect.right <= bounds.right + 1 &&
        rect.top >= bounds.top - 1 && rect.bottom <= bounds.bottom + 1 &&
        (rect.right <= exclusion.left || rect.left >= exclusion.right);
});
