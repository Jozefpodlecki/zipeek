
const topbar = document.querySelector('[data-topbar]');
const toggle = document.querySelector('[data-theme-toggle]');
return !!topbar && !!toggle && topbar.contains(toggle);
