
const partner = [...document.querySelectorAll('[data-cloud-side]')].find(cloud =>
    cloud.dataset.cloudSide === 'right' &&
    cloud.dataset.cloudPairId === arguments[0]
);
return partner?.dataset.cloudHint === 'true';
