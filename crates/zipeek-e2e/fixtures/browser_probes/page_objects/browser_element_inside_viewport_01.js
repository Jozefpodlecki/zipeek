
const element = document.querySelector(arguments[0]);
if (!element) return false;
const bounds = element.getBoundingClientRect();
return bounds.top >= 0 && bounds.bottom <= innerHeight && bounds.left >= 0 && bounds.right <= innerWidth;
