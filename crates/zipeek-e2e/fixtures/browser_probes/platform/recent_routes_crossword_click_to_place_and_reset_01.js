
const board = document.querySelector('[data-crossword-board]');
const box = board?.getBoundingClientRect();
return Boolean(box && box.width >= 200 && box.height >= 200 && board.querySelectorAll('[data-crossword-cell]').length >= 4);
