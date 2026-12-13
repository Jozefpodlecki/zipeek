const entry = document.querySelector('[data-welcome-enter]');
const finish = document.querySelector('[data-onboarding-finish]');
return {
    boundary: !!document.querySelector('[data-database-state]'),
    failed: !!document.querySelector('[data-welcome-database-state="failed"]'),
    enter: !!entry && !entry.disabled,
    finish: !!finish && !finish.disabled,
};
