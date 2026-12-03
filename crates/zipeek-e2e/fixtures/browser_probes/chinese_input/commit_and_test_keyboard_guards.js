
const input = document.querySelector(arguments[0]), text = arguments[1];
input.value = text;
input.dispatchEvent(new CompositionEvent('compositionend', {bubbles: true, data: text}));
input.dispatchEvent(new InputEvent('input', {
    bubbles: true, data: text, inputType: 'insertText', isComposing: false
}));
const guards = [
    {isComposing: true, keyCode: 13},
    {isComposing: false, keyCode: 229}
];
return guards.map(guard => {
    const enter = new KeyboardEvent('keydown', {
        key: 'Enter', code: 'Enter', bubbles: true, cancelable: true, ...guard
    });
    input.dispatchEvent(enter);
    return !enter.defaultPrevented;
});
