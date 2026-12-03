
const clouds = [...document.querySelectorAll('[data-cloud-velocity]')];
return clouds.map(cloud => Number(cloud.getAttribute('data-cloud-velocity')));
