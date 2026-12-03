
const toggle = document.querySelector('[data-theme-toggle]');
const topbar = document.querySelector('[data-topbar]');
if (!toggle || !topbar) return false;
const r = toggle.getBoundingClientRect();
return r.top >= 0 && r.bottom <= topbar.getBoundingClientRect().bottom &&
    innerWidth - r.right <= 24;
