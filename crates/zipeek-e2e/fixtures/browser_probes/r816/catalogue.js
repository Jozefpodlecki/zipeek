const original = Worker.prototype.postMessage;
window.catalogueProbe = { requests: 0, failNext: false, hold: false, pending: [] };
Worker.prototype.postMessage = function(message, ...rest) {
    const probe = window.catalogueProbe;
    if (message.type === 'CREATE_PREPARED' && typeof message.data?.[1] === 'string' && message.data[1].includes("SELECT 'part_of_speech' AS kind")) {
        probe.requests++;
        if (probe.failNext) {
            probe.failNext = false;
            message = {...message, data: [message.data[0], 'SELECT r816_deliberate_missing_column']};
        }
        if (probe.hold) {
            probe.pending.push(() => original.call(this, message, ...rest));
            return;
        }
    }
    return original.call(this, message, ...rest);
};
window.releaseCatalogue = () => {
    catalogueProbe.hold = false;
    for (const send of catalogueProbe.pending.splice(0)) send();
};
