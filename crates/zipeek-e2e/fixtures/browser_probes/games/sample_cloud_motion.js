
const cloud = document.querySelector(arguments[0]);
const baseline = window.__cloudMotionBaseline;
return [
    baseline.travel,
    Number(cloud.getAttribute('data-cloud-motion-progress')),
    performance.now() - baseline.timestamp,
    baseline.speed
];
