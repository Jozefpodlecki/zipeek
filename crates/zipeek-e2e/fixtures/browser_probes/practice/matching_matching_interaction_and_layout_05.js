
const label = document.querySelector('[data-practice-pinyin]');
const listen = document.querySelector('[data-listen]');
return !!label && !!listen &&
    label.getBoundingClientRect().bottom <= listen.getBoundingClientRect().top;
