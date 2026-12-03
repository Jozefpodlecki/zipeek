
const labels = [...document.querySelectorAll('[data-practice-pinyin]')];
return labels.length > 0 && labels.every(label => {
    const listen = label.closest('[data-match-card]')?.querySelector('[data-listen]');
    return !!label.textContent?.trim() && !!listen &&
        label.getBoundingClientRect().right <= listen.getBoundingClientRect().left;
});
