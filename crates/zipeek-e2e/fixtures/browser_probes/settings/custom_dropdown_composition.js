const input = document.querySelector('[data-gallery-autocomplete="local"]');
if (!input) throw new Error('Missing autocomplete input');
const phase = arguments[0], text = arguments[1];
if (phase === 'start') {
    input.focus();
    input.dispatchEvent(new CompositionEvent('compositionstart', {bubbles: true}));
    input.value = text;
    input.dispatchEvent(new InputEvent('input', {
        bubbles: true, data: text, inputType: 'insertCompositionText', isComposing: true
    }));
} else if (phase === 'end') {
    input.value = text;
    input.dispatchEvent(new CompositionEvent('compositionend', {bubbles: true, data: text}));
    input.dispatchEvent(new InputEvent('input', {
        bubbles: true, data: text, inputType: 'insertText', isComposing: false
    }));
} else {
    throw new Error('Unknown composition phase');
}
return true;
