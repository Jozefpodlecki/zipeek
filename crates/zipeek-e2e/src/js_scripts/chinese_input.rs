pub const WAIT_FOR_VALUE: &str = r#"
const selector = arguments[0], expected = arguments[1], done = arguments[arguments.length - 1];
const deadline = performance.now() + 3000;
function inspect() {
    const input = document.querySelector(selector);
    if (input && input.value === expected) return done(true);
    if (performance.now() >= deadline) return done(false);
    requestAnimationFrame(inspect);
}
inspect();
"#;

pub const INSERT_FROM_PASTE: &str = r#"
const input = document.querySelector(arguments[0]), text = arguments[1];
if (!input || document.activeElement !== input || input.disabled) return false;
input.setRangeText(text, input.selectionStart, input.selectionEnd, 'end');
input.dispatchEvent(new InputEvent('input', {
    bubbles: true, inputType: 'insertFromPaste', data: text, isComposing: false
}));
return true;
"#;

pub const START_SYNCHRONOUS_COMPOSITION: &str = r#"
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
"#;

pub const COMMIT_AND_TEST_KEYBOARD_GUARDS: &str = r#"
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
"#;

pub const INPUT_HAS_FOCUS: &str = r#"
return document.activeElement === document.querySelector(arguments[0]);
"#;

pub const COMPLETED_OUTCOME: &str = r#"
const id = location.hash.match(/\/practice\/session\/([^/?]+)/)?.[1];
if (!id) throw new Error('Missing current Practice session');
const saved = JSON.parse(localStorage.getItem('zipeek.practice.session.v1.' + id));
return saved.steps[saved.current - 1].outcome;
"#;
