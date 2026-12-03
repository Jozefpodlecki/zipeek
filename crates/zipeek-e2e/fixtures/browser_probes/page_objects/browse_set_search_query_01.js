
const input = document.querySelector('[data-browse-query]');
if (!input) return false;
const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
setter.call(input, arguments[0]);
input.dispatchEvent(new Event('input', { bubbles: true }));
return true;
