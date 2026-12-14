const exercise = document.querySelector('[data-exercise="character-builder"]');
const bank = exercise?.querySelector('[data-character-bank]');
const review = exercise?.querySelector('[data-exercise-review-slot]');
const action = review?.querySelector('[data-practice-primary-action]');
const progress = document.querySelector('.practice-compact-progress');
return !!(bank && review && progress && progress.getClientRects().length)
    && document.documentElement.scrollWidth <= innerWidth + 1
    && bank.scrollWidth <= bank.clientWidth + 1
    && review.dataset.reviewMode === 'local'
    && review.getBoundingClientRect().height <= 160
    && (!action || (action.getBoundingClientRect().height >= 48 && action.getBoundingClientRect().width >= 48));
