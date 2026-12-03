
const left = [...document.querySelectorAll('[data-cloud-side=left][data-cloud-pair-id]')].filter(el => !el.disabled);
const right = [...document.querySelectorAll('[data-cloud-side=right][data-cloud-pair-id]')].filter(el => !el.disabled);
const other = right.find(el => el.dataset.cloudPairId !== left[0]?.dataset.cloudPairId);
if (!left[0] || !other) return false;
left[0].click();
other.click();
return true;
