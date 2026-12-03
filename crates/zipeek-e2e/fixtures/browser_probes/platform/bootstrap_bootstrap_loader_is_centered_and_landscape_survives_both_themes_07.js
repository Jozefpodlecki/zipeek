
const panel = document.querySelector('.loading-panel');
if (!panel) return false;
const r = panel.getBoundingClientRect();
return r.top >= 0 && r.bottom <= innerHeight && r.left >= 0 && r.right <= innerWidth &&
    Math.abs(r.top + r.height / 2 - innerHeight / 2) < 1;
