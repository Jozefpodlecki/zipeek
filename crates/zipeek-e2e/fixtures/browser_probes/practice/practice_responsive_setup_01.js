const bar = document.querySelector('[data-practice-exercise-stages]');
const navigation = document.querySelector('[data-practice-navigation]');
if (!bar || !navigation) return false;
const categories = [...bar.querySelectorAll('[data-practice-exercise-skill]')];
return document.documentElement.scrollWidth <= innerWidth + 1
    && bar.scrollWidth <= bar.clientWidth + 1
    && getComputedStyle(navigation).position === 'sticky'
    && categories.length === 6
    && categories.every(button => button.getBoundingClientRect().height >= 44 && button.textContent.trim());
