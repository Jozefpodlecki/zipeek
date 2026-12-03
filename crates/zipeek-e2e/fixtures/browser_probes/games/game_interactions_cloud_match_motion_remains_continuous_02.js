
const controller = document.querySelector('[data-cloud-motion-controller]');
if (!controller) return false;
const arena = controller.getBoundingClientRect();
const movingClouds = [...document.querySelectorAll('[data-cloud-side][data-cloud-motion-progress]')];
return movingClouds.length > 0 && movingClouds.every(cloud => {
    const bounds = cloud.getBoundingClientRect();
    const side = cloud.getAttribute('data-cloud-side');
    return side === 'left'
        ? bounds.left < arena.left + bounds.width * 0.35
        : bounds.right > arena.right - bounds.width * 0.35;
});
