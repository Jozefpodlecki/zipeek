const form = document.querySelector('[data-remote-provider-configuration]');
const options = [...form.querySelectorAll('[data-provider-options] label')];
const save = form.querySelector('[data-remote-provider-save]');
const rect = form.getBoundingClientRect();
const selected = form.querySelector('input:checked').closest('label');
const unselected = form.querySelector('input:not(:checked)').closest('label');
return {
    fits: form.scrollWidth <= form.clientWidth + 1 && rect.left >= 0 && rect.right <= innerWidth + 1,
    targets: options.every(option => option.getBoundingClientRect().height >= 44 && option.getBoundingClientRect().width >= 44),
    icons: options.every(option => option.querySelector('svg')),
    selected: getComputedStyle(selected).backgroundColor !== getComputedStyle(unselected).backgroundColor,
    save_compact: save.getBoundingClientRect().width <= 128 && save.getBoundingClientRect().width < rect.width - 4,
    save_theme: !save.classList.contains('bg-brand-action') && save.classList.contains('border-line'),
    notice: Boolean(form.querySelector('[data-provider-availability]')),
    fields: Boolean(form.querySelector('[data-remote-host-address]')),
};
