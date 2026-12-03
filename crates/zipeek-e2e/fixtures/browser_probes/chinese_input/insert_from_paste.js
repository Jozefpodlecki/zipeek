
const input = document.querySelector(arguments[0]), text = arguments[1];
if (!input || document.activeElement !== input || input.disabled) return false;
input.setRangeText(text, input.selectionStart, input.selectionEnd, 'end');
input.dispatchEvent(new InputEvent('input', {
    bubbles: true, inputType: 'insertFromPaste', data: text, isComposing: false
}));
return true;
