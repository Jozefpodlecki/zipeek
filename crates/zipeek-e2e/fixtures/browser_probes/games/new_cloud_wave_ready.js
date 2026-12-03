
const cloud = document.querySelector('[data-cloud-side][data-cloud-matched="false"]');
return !!cloud &&
    cloud.getAttribute('data-cloud-wave') !== arguments[0] &&
    cloud.hasAttribute('data-cloud-velocity');
