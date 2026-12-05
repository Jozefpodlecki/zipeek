const summary = document.querySelector('[data-practice-local-summary]');
const actions = summary?.querySelector('nav');
const toolbar = document.querySelector('[data-practice-session-toolbar]');
const bar = summary?.querySelector('[data-practice-verdict-bar]');
if (!actions || !toolbar || !bar) return false;
const top = toolbar.getBoundingClientRect().top;
const bottom = summary.getBoundingClientRect().bottom;
return document.documentElement.scrollWidth <= innerWidth &&
    document.documentElement.scrollHeight <= innerHeight &&
    actions.getBoundingClientRect().bottom <= innerHeight &&
    Math.abs((top + bottom) / 2 - innerHeight / 2) <= 12 &&
    bar.getBoundingClientRect().height >= 16 &&
    bar.querySelectorAll('[data-practice-verdict-segment]').length > 0;
