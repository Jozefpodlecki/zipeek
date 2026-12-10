const field = document.querySelector('[data-practice-ambient-vocabulary]');
const panel = document.querySelector('[data-component="local-practice-session-page"]');
if (!field || !panel) return false;
const bounds = field.getBoundingClientRect();
const exclusion = panel.getBoundingClientRect();
const glyphs = Array.from(field.querySelectorAll('[data-ambient-glyph]'));
return glyphs.length > 0 && glyphs.length <= 16 &&
    new Set(glyphs.map(glyph => glyph.textContent)).size === glyphs.length && glyphs.every(glyph => {
    const size = Number.parseFloat(glyph.style.getPropertyValue('--glyph-size'));
    const drift = Number.parseFloat(glyph.style.getPropertyValue('--glyph-drift'));
    const duration = Number.parseFloat(glyph.style.getPropertyValue('--glyph-duration'));
    if (size < 15.99 || size > 38 || Math.abs(drift) < 7.99 || Math.abs(drift) > 24 ||
        duration < 7 || duration > 14) return false;
    const children = Array.from(glyph.querySelectorAll('[data-ambient-character]'));
    if (glyph.dataset.ambientVariant === 'sequential') {
        if (children.length < 2 || children.length !== Array.from(glyph.textContent).length ||
            children.some((child, i) => child.textContent !== Array.from(glyph.textContent)[i])) return false;
        const delays = children.map(child => Number.parseFloat(child.style.getPropertyValue('--character-delay')));
        if (delays[0] !== 0 || delays.some((delay, i) => !Number.isFinite(delay) ||
            (i > 0 && (delay - delays[i - 1] < 0.199 || delay - delays[i - 1] > 0.601)))) return false;
        const revision = glyph.dataset.ambientRevision;
        children[0].dispatchEvent(new AnimationEvent('animationend', {
            animationName: 'ambient-character-reveal', bubbles: true,
        }));
        if (!glyph.isConnected || glyph.dataset.ambientRevision !== revision) return false;
    } else if (glyph.dataset.ambientVariant !== 'fade' || children.length !== 0) return false;
    const rect = glyph.getBoundingClientRect();
    return rect.left >= bounds.left - 1 && rect.right <= bounds.right + 1 &&
        rect.top >= bounds.top - 1 && rect.bottom <= bounds.bottom + 1 &&
        (rect.right <= exclusion.left || rect.left >= exclusion.right);
});
