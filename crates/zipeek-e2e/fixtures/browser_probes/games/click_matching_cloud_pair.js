
const clouds = [...document.querySelectorAll('[data-cloud-side]')];
for (const side of ['left', 'right']) {
    clouds.find(cloud =>
        cloud.dataset.cloudSide === side && cloud.dataset.cloudPairId === arguments[0]
    ).click();
}
