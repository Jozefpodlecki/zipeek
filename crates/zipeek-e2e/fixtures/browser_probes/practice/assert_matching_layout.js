
const board = document.querySelector('[data-matching]');
if (!board) {
    return false;
}

const boardBounds = board.getBoundingClientRect();
const cards = [...document.querySelectorAll('[data-match-card]')];
if (cards.length === 0 || cards.length % 2 !== 0) {
    return false;
}

const cardsFit = cards.every((card, index) => {
    const partner = cards[index ^ 1];
    if (!partner) {
        return false;
    }

    const bounds = card.getBoundingClientRect();
    const partnerBounds = partner.getBoundingClientRect();
    const listenButton = card.querySelector('[data-listen]');
    const listenBounds = listenButton?.getBoundingClientRect();
    const equalHeight = Math.abs(bounds.height - partnerBounds.height) < 1;
    const audioContained = !listenBounds || (
        listenBounds.bottom <= bounds.bottom &&
        listenBounds.top >= bounds.top
    );

    return equalHeight && audioContained;
});

return boardBounds.width <= 897 &&
    document.documentElement.scrollWidth <= innerWidth &&
    !getComputedStyle(board).backgroundColor.includes('rgba') &&
    cardsFit;
