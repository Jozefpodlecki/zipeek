const done = arguments[arguments.length - 1];
requestAnimationFrame(() => requestAnimationFrame(() => {
    const card = document.querySelector('[data-write-hanzi-character-navigation]');
    const rect = card.getBoundingClientRect();
    const buttons = [...card.querySelectorAll(':scope > button')];
    done({
        contained: buttons.length === 2 && buttons.every(button => {
            const b = button.getBoundingClientRect();
            return b.left >= rect.left - 1 && b.right <= rect.right + 1 && b.top >= rect.top - 1 && b.bottom <= rect.bottom + 1;
        }),
        fullHeight: buttons.length === 2 && buttons.every(button => Math.abs(button.getBoundingClientRect().height - rect.height) <= 3),
        overflow: document.documentElement.scrollWidth > innerWidth + 1,
    });
}));
