const field = document.querySelector('[data-welcome-ambient-hanzi]');
if (!field) return false;
const selector = '[data-ambient-glyph]';
const initial = Array.from(field.querySelectorAll(selector));
if (initial.length < 2) return false;
const delay = glyph => Number.parseFloat(glyph.style.getPropertyValue('--glyph-delay'));
const ordered = initial.slice().sort((a, b) => Number(a.dataset.ambientSlot) - Number(b.dataset.ambientSlot));
if (ordered.some((glyph, index) => !Number.isFinite(delay(glyph)) || delay(glyph) < 0.199 ||
    (index > 0 && delay(glyph) - delay(ordered[index - 1]) < 0.249))) return false;
for (const original of initial) {
    const glyphs = Array.from(field.querySelectorAll(selector));
    const slot = original.dataset.ambientSlot;
    const current = field.querySelector(`[data-ambient-slot="${slot}"]`);
    const revision = current.dataset.ambientRevision;
    current.dispatchEvent(new AnimationEvent('animationend', { animationName: 'ambient-cycle', bubbles: true }));
    const replacement = field.querySelector(`[data-ambient-slot="${slot}"]`);
    if (!replacement || replacement === current || current.isConnected ||
        replacement.dataset.ambientRevision === revision ||
        !(delay(replacement) >= 0.5 && delay(replacement) <= 2.5) ||
        glyphs.some(glyph => glyph !== current && glyph.parentElement !== field)) return false;
    current.dispatchEvent(new AnimationEvent('animationend', { animationName: 'ambient-cycle', bubbles: true }));
    if (field.querySelector(`[data-ambient-slot="${slot}"]`) !== replacement) return false;
    const active = Array.from(field.querySelectorAll(selector));
    if (active.length !== initial.length || new Set(active.map(glyph => glyph.textContent)).size !== active.length) return false;
}
return true;
