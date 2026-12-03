
const panel = document.querySelector('.loading-panel');
if (!panel) return false;
const r = panel.getBoundingClientRect();
return Math.abs(r.left + r.width / 2 - innerWidth / 2) < 1 && Math.abs(r.top + r.height / 2 - innerHeight / 2) < 1;
