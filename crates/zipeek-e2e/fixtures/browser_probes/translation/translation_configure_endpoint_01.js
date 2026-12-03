
const done = arguments[arguments.length - 1];
const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
for (const [selector, value] of [['[data-ai-base-url]', arguments[0]], ['[data-ai-model-setting]',
    arguments[1]]]) { const input = document.querySelector(selector);
if (!input) { done(false);
return;
} setter.call(input, value);
input.dispatchEvent(new Event('input', {bubbles: true}));
} requestAnimationFrame(() => requestAnimationFrame(() => done(true)));
