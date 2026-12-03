
const controller = document.querySelector('[data-cloud-motion-controller]');
if (!controller) return 0;
const arena = controller.getBoundingClientRect();
const clouds = [...document.querySelectorAll('[data-cloud-pair-id][data-cloud-side]')];
return clouds.filter(cloud => {
    const bounds = cloud.getBoundingClientRect();
    return bounds.right > arena.left + 20 &&
        bounds.left < arena.right - 20 &&
        bounds.bottom > arena.top &&
        bounds.top < arena.bottom;
}).length;
