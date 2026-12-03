
const controller = document.querySelector('[data-cloud-motion-controller]');
if (!controller) return false;
const arena = controller.getBoundingClientRect();
const clouds = [...document.querySelectorAll('[data-cloud-side][data-cloud-matched="false"]')];
return clouds.length > 0 && clouds.every(cloud => {
    const bounds = cloud.getBoundingClientRect();
    return cloud.dataset.cloudSide === 'left'
        ? bounds.left < arena.left + bounds.width * 0.9
        : bounds.right > arena.right - bounds.width * 0.9;
});
