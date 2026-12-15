const anchor = document.querySelector(arguments[0]);
const menu = anchor && document.getElementById(anchor.getAttribute('aria-controls'));
if (!menu || !menu.matches(':popover-open')) return false;
const bounds = menu.getBoundingClientRect();
return bounds.left >= 0 && bounds.top >= 0 && bounds.right <= innerWidth + 1 &&
    bounds.bottom <= innerHeight + 1 && menu.contains(document.activeElement);
