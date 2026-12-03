
const input = document.querySelector(arguments[0]);
input.dispatchEvent(new CompositionEvent('compositionstart', {bubbles: true, data: ''}));
input.value = 'ni';
input.dispatchEvent(new InputEvent('input', {
    bubbles: true, data: 'ni', inputType: 'insertCompositionText', isComposing: true
}));
const enter = new KeyboardEvent('keydown', {
    key: 'Enter', code: 'Enter', bubbles: true, cancelable: true
});
input.dispatchEvent(enter);
return !enter.defaultPrevented;
