
const link = document.querySelector('a[aria-label="All games"]');
if (!link) return false;
const rect = link.getBoundingClientRect();
const x = rect.left + rect.width / 2;
const y = rect.top + rect.height / 2;
return y > 0 && y < innerHeight && link.contains(document.elementFromPoint(x, y));
