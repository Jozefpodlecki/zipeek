
const cloud = [...document.querySelectorAll('[data-cloud-side]')].find(cloud =>
    cloud.dataset.cloudSide === arguments[0] &&
    cloud.dataset.cloudPairId === arguments[1]
);
if (!cloud) throw new Error('Cloud with requested side and pair ID not found');
cloud.click();
