const form = document.querySelector('[data-remote-provider-configuration]');
const provider = form?.querySelector('[data-ai-provider-preference-option]:checked');
const stored = JSON.parse(localStorage.getItem('zipeek.preferences.v1') || '{}');
return {
    transport: form?.getAttribute('data-remote-transport') ?? null,
    provider: provider?.value ?? null,
    address: form?.querySelector('[data-remote-host-address]')?.value ?? null,
    port: form?.querySelector('[data-remote-host-port]')?.value ?? null,
    origin: form?.querySelector('[data-remote-host-origin]')?.textContent ?? null,
    feedback: form?.querySelector('[data-remote-provider-feedback]')?.getAttribute('data-remote-provider-feedback') ?? null,
    validation: form?.querySelector('[data-remote-provider-validation]')?.textContent ?? null,
    dirty: form?.getAttribute('data-provider-dirty') === 'true',
    save_disabled: form?.querySelector('[data-remote-provider-save]')?.disabled ?? null,
    notice: Boolean(form?.querySelector('[data-provider-availability]')),
    saved: stored.ai_provider_preference ?? null,
    managed_option: Boolean(form?.querySelector('[data-ai-provider-preference-option="managed_local"]')),
    managed_services: Boolean(document.querySelector('[data-managed-service-list]')),
    updates: Boolean(document.querySelector('[data-settings-tab-button="updates"]')),
};
