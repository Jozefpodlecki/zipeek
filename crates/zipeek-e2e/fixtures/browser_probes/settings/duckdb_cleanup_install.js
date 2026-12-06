const stallFlush = arguments[0];
const originalPost = Worker.prototype.postMessage;
const originalTerminate = Worker.prototype.terminate;
const originalRemove = Worker.prototype.removeEventListener;
const originalRemoveDescriptor = Object.getOwnPropertyDescriptor(Worker.prototype, "removeEventListener");
const workers = new WeakMap();
const sessions = [];
let stalled = false;

Worker.prototype.postMessage = function (message, ...rest) {
    if (message?.type === 'OPEN' && message.data?.path === 'opfs://zipeek-personal-probe.duckdb') {
        const session = { operations: [], terminated: false, detachedListeners: [] };
        sessions.push(session);
        workers.set(this, session);
    }
    const session = workers.get(this);
    if (session) {
        const type = message?.type;
        if (type === 'RUN_QUERY' && /^CHECKPOINT\b/i.test(message.data?.[1] ?? '')) {
            session.operations.push('CHECKPOINT');
        } else if (['DISCONNECT', 'FLUSH_FILES', 'DROP_FILE', 'DROP_FILES', 'RESET'].includes(type)) {
            session.operations.push(type);
        }
        if (type === 'FLUSH_FILES') {
            if (stallFlush && !stalled) {
                stalled = true;
                session.operations.push('FLUSH_STALLED');
                return;
            }
            const requestId = message.messageId;
            const listener = event => {
                if (event.data?.requestId !== requestId) return;
                this.removeEventListener('message', listener);
                session.operations.push(event.data.type === 'OK' ? 'FLUSH_ACK' : 'FLUSH_ERROR');
            };
            this.addEventListener('message', listener);
        }
    }
    return originalPost.call(this, message, ...rest);
};
Worker.prototype.terminate = function (...args) {
    const session = workers.get(this);
    if (session && !session.terminated) {
        session.terminated = true;
        session.operations.push('TERMINATE');
    }
    return originalTerminate.apply(this, args);
};
Worker.prototype.removeEventListener = function (type, ...rest) {
    const session = workers.get(this);
    if (session?.terminated) session.detachedListeners.push(type);
    return originalRemove.call(this, type, ...rest);
};
window.__zipeekCleanupProbe = {
    sessions,
    restore() {
        Worker.prototype.postMessage = originalPost;
        Worker.prototype.terminate = originalTerminate;
        if (originalRemoveDescriptor) {
            Object.defineProperty(Worker.prototype, "removeEventListener", originalRemoveDescriptor);
        } else {
            delete Worker.prototype.removeEventListener;
        }
        delete window.__zipeekCleanupProbe;
    }
};
