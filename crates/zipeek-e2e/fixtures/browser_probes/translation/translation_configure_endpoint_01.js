const done = arguments[arguments.length - 1];
const values = [arguments[0], arguments[1]];
const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
const nextFrame = () => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
(async () => {
    document.querySelector('[data-ai-provider="lmstudio"]')?.click();
    await nextFrame();
    for (const [index, selector] of ['[data-ai-base-url]', '[data-ai-model-setting]'].entries()) {
        const input = document.querySelector(selector);
        if (!input) return done(false);
        input.focus();
        setter.call(input, values[index]);
        input.dispatchEvent(new Event('input', {bubbles: true}));
        await nextFrame();
        input.blur();
        await nextFrame();
    }
    done(true);
})().catch(() => done(false));
