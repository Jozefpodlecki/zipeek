
const done = arguments[arguments.length - 1];
const levels = document.querySelector('[data-vocabulary-panel="source"] [role="group"][aria-label$="levels"]');
const bands = levels ? Array.from(levels.querySelectorAll('button')) : [];
const firstBand = bands.find(button => button.textContent.trim() === '1');
const sixthBand = bands.find(button => button.textContent.trim() === '6');
if (!firstBand || !sixthBand) return done(false);
firstBand.click();
const deadline = performance.now() + 10000;
function after() {
    if (firstBand.getAttribute('aria-pressed') === 'false') {
        sixthBand.click();
        return done(true);
    }
    if (performance.now() >= deadline) return done(false);
    requestAnimationFrame(after);
}
after();
