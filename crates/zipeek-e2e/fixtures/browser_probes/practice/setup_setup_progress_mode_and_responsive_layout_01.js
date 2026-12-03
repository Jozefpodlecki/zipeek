
return [...document.querySelectorAll('[data-practice-exercise][aria-describedby]')].every(button => {
    const descriptionId = button.getAttribute('aria-describedby');
    const target = document.getElementById(descriptionId);
    return target && target.textContent.trim().length > 0;
});
