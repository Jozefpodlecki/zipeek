
const s = getComputedStyle(document.activeElement);
return document.activeElement.matches('[data-theme-toggle]:focus-visible') && s.outlineStyle !== 'none' &&
    parseFloat(s.outlineWidth) >= 3 && s.outlineOffset === '1px';
