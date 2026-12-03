
const hud = document.querySelector('[data-component=cloud-match-hud]');
const clouds = [...document.querySelectorAll('[data-cloud-side]:not([data-cloud-ghost])')];
return !!hud && hud.textContent.includes('Continuous') &&
    clouds.length > 0 && clouds.every(cloud => cloud.dataset.cloudWave === '0');
