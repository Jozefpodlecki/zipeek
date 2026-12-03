
const clouds = [...document.querySelectorAll('[data-cloud-pair-id][data-cloud-side]')];
return clouds.length > 0 &&
    clouds.every(cloud => cloud.hasAttribute('data-cloud-motion-progress'));
