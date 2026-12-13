const page = document.querySelector('[data-component="settings-page"]');
const button = page?.querySelector(`[data-settings-tab-button="${arguments[0]}"]`);
const visible = element => Boolean(element && element.getClientRects().length && getComputedStyle(element).visibility !== 'hidden');
return {
    section: page?.getAttribute('data-settings-tab') ?? null,
    view: page?.getAttribute('data-settings-view') ?? null,
    navigation_visible: visible(page?.querySelector('[data-settings-tabs]')),
    panel_visible: visible(page?.querySelector('[data-settings-active-panel]')),
    back_visible: visible(page?.querySelector('[data-settings-back]')),
    target_present: Boolean(button),
    target_visible: visible(button),
    target_current: button?.getAttribute('aria-current') === 'true',
};
