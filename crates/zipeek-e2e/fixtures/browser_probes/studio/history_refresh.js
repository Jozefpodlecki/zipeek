const operation = arguments[0];
if (operation === 'expire') {
    window.studioHistoryRefresh = {clock: Date.now, echoes: 0};
    const now = Date.now();
    Date.now = () => now + 2 * 86400000;
} else if (operation === 'notify') {
    Date.now = studioHistoryRefresh.clock;
    const channel = studioHistoryRefresh.channel = new BroadcastChannel('zipeek-learning-changes');
    channel.onmessage = () => studioHistoryRefresh.echoes++;
    channel.postMessage('learning_changed');
 } else if (operation === 'watch') {
    const list = document.querySelector('#write-hanzi-suggestions');
    const row = list.querySelector('[data-word-id]');
    const refresh = document.querySelector('button[aria-label="Refresh search"]');
    const state = window.studioStableResults = {list, row, refresh, removed: 0};
    state.observer = new MutationObserver(records => {
        for (const record of records) {
            for (const removed of record.removedNodes) {
                if (removed === row || removed.contains?.(row)) state.removed++;
            }
        }
    });
    state.observer.observe(list.parentElement, {childList: true, subtree: true});
} else if (operation === 'verify') {
    const state = studioStableResults;
    state.observer.disconnect();
    return state.removed === 0 && state.row.isConnected && state.refresh.isConnected && document.querySelector('#write-hanzi-suggestions') === state.list;
} else if (operation === 'cleanup') {
    Date.now = studioHistoryRefresh.clock;
    studioHistoryRefresh.channel.close();
    return studioHistoryRefresh.echoes;
} else {
    throw new Error('Unexpected Studio refresh fixture operation');
}
