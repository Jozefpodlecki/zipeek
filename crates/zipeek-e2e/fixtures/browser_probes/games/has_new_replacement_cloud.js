
return [...document.querySelectorAll("[data-cloud-side='left']")].some(cloud =>
    !arguments[0].includes(cloud.dataset.cloudPairId) &&
    cloud.dataset.cloudMotionProgress &&
    !cloud.disabled
);
