
const ring = document.querySelector('[data-summary-ring]');
return !!ring && ring.width > 0 && document.documentElement.scrollWidth <= innerWidth;
