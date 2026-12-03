
const cell = document.querySelector('[aria-label="Hanzi crossword squares"] button');
if (!cell) return false;
const style = getComputedStyle(cell);
return style.display === 'flex' && style.alignItems === 'center' &&
    style.justifyContent === 'center' && style.overflow === 'hidden';
