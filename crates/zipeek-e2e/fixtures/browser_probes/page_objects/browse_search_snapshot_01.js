
const input = document.querySelector('[data-browse-query]');
const cards = Array.from(document.querySelectorAll('[data-component="browse-result"]'));
return {
    query: input?.value ?? null,
    headwords: cards.map(card =>
        card.querySelector('[data-browse-headword]')?.textContent?.trim() ?? ''
    ),
    ids: cards.map(card => card.getAttribute('data-browse-word-id')),
    loading: !!document.querySelector('[data-browse-loading]'),
    error: document.querySelector('[data-browse-error]')?.textContent?.trim() ?? null,
    empty: document.querySelector('[data-browse-empty]')?.textContent?.trim() ?? null
};
