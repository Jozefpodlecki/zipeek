
const link = document.querySelector('[data-skip-link]');
if (!link) return false;
const href = link.getAttribute('href');
return Boolean(href && href.startsWith('#') && document.getElementById(href.slice(1)) !== null);
