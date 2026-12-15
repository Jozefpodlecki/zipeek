const anchor = document.querySelector(arguments[0]);
if (!anchor) return false;
const kind = arguments[1];
if (kind === 'right-click') {
    anchor.scrollIntoView({block: 'center', inline: 'nearest'});
    return !anchor.dispatchEvent(new MouseEvent('contextmenu', {
        bubbles: true, cancelable: true, button: 2,
        clientX: innerWidth - 1, clientY: innerHeight - 1,
    }));
}
if (kind === 'keyboard') {
    anchor.focus();
    return !anchor.dispatchEvent(new KeyboardEvent('keydown', {
        bubbles: true, cancelable: true, key: 'F10', shiftKey: true,
    }));
}
const rect = anchor.getBoundingClientRect();
if (kind === 'touch-down' || kind === 'touch-up') {
    return !anchor.dispatchEvent(new PointerEvent(kind === 'touch-down' ? 'pointerdown' : 'pointerup', {
        bubbles: true, cancelable: true, pointerType: 'touch', isPrimary: true,
        pointerId: 1, button: 0, clientX: rect.left + 4, clientY: rect.top + 4,
    }));
}
if (kind === 'touch-click') {
    return !anchor.dispatchEvent(new MouseEvent('click', {
        bubbles: true, cancelable: true, button: 0, detail: 1,
    }));
}
return false;
