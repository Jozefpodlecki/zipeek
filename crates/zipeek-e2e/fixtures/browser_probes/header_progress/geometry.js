const done = arguments[arguments.length - 1];
const header = document.querySelector('[data-component="app-header"]');
const trigger = document.querySelector('[data-learning-progress] button');
const art = trigger?.querySelector('svg[data-header-cloud-art]');
if (!header || !trigger || !art) return done({error: 'Missing cloud ribbon'});
const h = header.getBoundingClientRect();
const t = trigger.getBoundingClientRect();
const r = art.getBoundingClientRect();
const brand = header.querySelector('[data-brand-link]').getBoundingClientRect();
const theme = header.querySelector('[data-theme-toggle]').getBoundingClientRect();
const menu = header.querySelector('[data-drawer-toggle]').getBoundingClientRect();
const matrix = art.querySelector('g').getScreenCTM();
done({
    headerHeight: h.height,
    artWidth: r.width,
    isotropic: Math.abs(matrix.a - matrix.d) < 0.000001 && Math.abs(matrix.b) < 0.000001 && Math.abs(matrix.c) < 0.000001,
    separate: brand.right <= t.left && t.right <= theme.left && menu.right <= brand.left,
    inViewport: t.left >= 0 && theme.right <= innerWidth && menu.left >= 0,
    noOverflow: document.documentElement.scrollWidth <= innerWidth,
    artInsideTrigger: r.left >= t.left && r.right <= t.right && r.top >= t.top && r.bottom <= t.bottom
});
