
const root = document.querySelector('#root');
return !!root && !!window.backdropBeforeToggle &&
    window.backdropBeforeToggle === document.querySelector('.app-backdrop') &&
    !root.contains(window.backdropBeforeToggle);
