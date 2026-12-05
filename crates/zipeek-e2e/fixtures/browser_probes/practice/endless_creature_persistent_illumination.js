const done = arguments[arguments.length - 1];
const deadline = performance.now() + 4000;
function check() {
    const layer = document.querySelector('[data-endless-illumination="20"]');
    const pulse = document.querySelector('.practice-creature-endless-pulse');
    const valid = !!(layer && pulse && Number(getComputedStyle(layer).opacity) >= 0.19 && Number(getComputedStyle(pulse).opacity) < 0.01);
    if (valid || performance.now() >= deadline) done(valid);
    else requestAnimationFrame(check);
}
check();
