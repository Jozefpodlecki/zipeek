const pane = document.querySelector('[data-services-pane="managed"]');
const popup = document.querySelector('[data-service-identity="ai"]:popover-open');
const cards = [...pane.querySelectorAll('[data-native-service]')];
const rect = popup.getBoundingClientRect();
const identity = popup.querySelector('[data-part="process-identity"]');
const popupTargets = [...popup.querySelectorAll('button, summary')].filter(control => control.getClientRects().length);
const initialScroll = popup.scrollTop;
popup.scrollTop = popup.scrollHeight;
const visibleControl = control => {
    const bounds = control.getBoundingClientRect();
    const hit = document.elementFromPoint(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
    return bounds.top >= rect.top - 1 && bounds.bottom <= rect.bottom + 1 && control.contains(hit);
};
const closeAndCopyReachable = visibleControl(popup.querySelector('[data-part="close"]'))
    && visibleControl(popup.querySelector('[aria-label="Copy diagnostics"]'));
popup.scrollTop = initialScroll;
return {
    fits: rect.left >= -1 && rect.top >= -1 && rect.right <= innerWidth + 1 && rect.bottom <= innerHeight + 1,
    closeAndCopyReachable,
    popupNoOverflow: popup.scrollWidth <= popup.clientWidth + 1,
    compact: popup.dataset.density === 'compact',
    identityCollapsed: !identity.open,
    compactHeight: rect.height <= (innerWidth >= 1024 ? 400 : 450) && popup.scrollHeight <= popup.clientHeight + 1,
    popupTargets: innerWidth >= 1024 || popupTargets.every(control => control.getBoundingClientRect().height >= 47),
    noOverflow: cards.every(card => card.scrollWidth <= card.clientWidth + 1),
    targets: innerWidth >= 1024 || cards.every(card => [...card.querySelectorAll('button:not([data-part="close"])')].filter(button => button.getClientRects().length).every(button => button.getBoundingClientRect().height >= 47)),
};
