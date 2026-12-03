const button = document.querySelector('[data-practice-start]:not([disabled])');
if (!button) return false;
button.click();
button.click();
return true;
