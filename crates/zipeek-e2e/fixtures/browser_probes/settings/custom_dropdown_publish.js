const action = arguments[0];
const button = Array.from(document.querySelectorAll('[data-gallery-publish]'))
    .find(element => element.dataset.galleryPublish === action);
if (!button) throw new Error('Missing gallery publication control');
button.click();
return true;
