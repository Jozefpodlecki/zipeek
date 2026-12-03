
const clouds = [...document.querySelectorAll('[data-cloud-side]')];
const matching = side => clouds.find(cloud =>
    cloud.dataset.cloudSide === side &&
    cloud.dataset.cloudPairId === arguments[0]
);
const left = matching('left');
const right = matching('right');
return !!left && !!right &&
    left.disabled && right.disabled &&
    getComputedStyle(left).visibility === 'hidden' &&
    getComputedStyle(right).visibility === 'hidden';
