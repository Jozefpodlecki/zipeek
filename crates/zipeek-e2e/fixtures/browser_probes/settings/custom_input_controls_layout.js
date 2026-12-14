const scopes = [...document.querySelectorAll("[data-gallery-toggle-examples], [data-gallery-numeric-controls]")];
const controls = scopes.flatMap(scope => [...scope.querySelectorAll("input[type=checkbox], input[type=number], input[type=range]")]);
const bounds = controls.map(control => ({ name: control.getAttribute("aria-label") || control.dataset.galleryCheckbox || control.dataset.gallerySwitch, height: control.getBoundingClientRect().height }));
return {
    touchTargets: controls.length >= 10 && bounds.every(bound => bound.height >= 47.5),
    noOverflow: scopes.length === 2 && scopes.every(scope => scope.scrollWidth <= scope.clientWidth + 1),
    bounds,
};
