
const cloud = document.querySelector(arguments[0]);
if (!cloud) throw new Error('Cannot capture motion baseline: cloud not found');
window.__cloudMotionBaseline = {
    travel: Number(cloud.getAttribute('data-cloud-motion-progress')),
    timestamp: performance.now(),
    speed: Number(cloud.getAttribute('data-cloud-velocity'))
};
