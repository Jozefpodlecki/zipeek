const input = document.querySelector('#write-hanzi-search');
const term = arguments[0];
const position = input.value.indexOf(term) + term.length;
input.setSelectionRange(position, position);
input.dispatchEvent(new Event('select', {bubbles: true}));
