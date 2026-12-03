
const s = getComputedStyle(document.querySelector('[data-navigation-tiles] > a'));
return [matchMedia('(prefers-reduced-motion: reduce)').matches, s.translate, s.transform, s.transitionProperty];
