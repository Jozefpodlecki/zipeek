
const cards=[...document.querySelectorAll('[data-match-feedback=correct]')];
return cards.length===8 && cards.every(card=>getComputedStyle(card).animationName==='none' &&
    Number(getComputedStyle(card).opacity)===1 && card.querySelector('[aria-label=Correct]')!==null);
