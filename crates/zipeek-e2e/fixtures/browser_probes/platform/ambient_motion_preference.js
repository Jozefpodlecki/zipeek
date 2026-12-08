const reduced = arguments[0];
const practice = arguments[1] === 'practice';
const done = arguments[arguments.length - 1];
const deadline = performance.now() + 2000;
function check() {
    const field = document.querySelector(practice ? '[data-practice-ambient-vocabulary]' : '[data-welcome-ambient-hanzi]');
    const glyphs = Array.from(field?.querySelectorAll('[data-ambient-glyph]') ?? []);
    const matches = matchMedia('(prefers-reduced-motion: reduce)').matches === reduced;
    const correct = !!field && matches && (practice && reduced ?
        getComputedStyle(field).display === 'none' && glyphs.length === 0 :
        glyphs.length > 0 && glyphs.every(glyph => {
            const style = getComputedStyle(glyph);
            return reduced ? style.animationName === 'none' && Math.abs(Number(style.opacity) - 0.15) < 0.01 :
                style.animationName === 'ambient-cycle';
        }));
    if (correct || performance.now() >= deadline) done(correct);
    else requestAnimationFrame(check);
}
requestAnimationFrame(() => requestAnimationFrame(check));
