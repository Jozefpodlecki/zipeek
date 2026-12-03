
const next = document.querySelector('[data-match-next]');
if (!next) return false;
const bounds = next.getBoundingClientRect();
return document.documentElement.scrollWidth <= innerWidth &&
    bounds.top >= 0 && bounds.bottom <= innerHeight;
