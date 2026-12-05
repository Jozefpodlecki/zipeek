(() => {
if (window.practiceExchangeTrace) return;
const post = Worker.prototype.postMessage;
const trace = window.practiceExchangeTrace = {
    frames: [],
    running: false,
    holdNext: false,
    heldFrames: 0,
    release: null,
    begin(delayed) {
        this.frames = [];
        this.holdNext = delayed;
        this.heldFrames = 0;
        this.released = false;
        this.responded = false;
        this.autoRelease = true;
        this.running = true;
    }
};
Worker.prototype.postMessage = function (message, ...rest) {
    if (trace.holdNext && document.querySelector('[data-component="local-practice-session-page"]') && message.type === 'CREATE_PREPARED'
        && JSON.stringify(message.data).includes('lexical_entries')) {
        trace.holdNext = false;
        const worker = this;
        const response = event => {
            if (event.data.requestId === message.messageId) {
                trace.responded = true;
                worker.removeEventListener('message', response);
            }
        };
        worker.addEventListener('message', response);
        trace.release = () => {
            trace.released = true;
            return post.call(worker, message, ...rest);
        };
        return;
    }
    return post.call(this, message, ...rest);
};
const rectangle = element => {
    if (!element) return null;
    const {x, y, width, height} = element.getBoundingClientRect();
    return {x, y, width, height};
};
const visible = element => element && element.getClientRects().length > 0
    && getComputedStyle(element).visibility !== 'hidden'
    && !element.classList.contains('sr-only');
function sample(time) {
    if (trace.running) {
        const region = document.querySelector('[data-practice-exercise-transition]');
        const exercise = document.querySelector('[data-component="practice-session-exercise"]');
        const frame = document.querySelector('[data-practice-exercise-frame]');
        trace.frames.push({
            time,
            session: !!document.querySelector('[data-component="local-practice-session-page"]'),
            scrollHeight: document.documentElement.scrollHeight,
            clientHeight: document.documentElement.clientHeight,
            scrollY,
            workspace: rectangle(document.querySelector('[data-practice-exercise-workspace]')),
            exercise: rectangle(exercise),
            step: frame?.getAttribute('aria-label'),
            state: region?.dataset.state,
            busy: region?.getAttribute('aria-busy'),
            inert: region?.firstElementChild?.inert ?? null,
            opacity: region ? getComputedStyle(region).opacity : null,
            transform: region ? getComputedStyle(region).transform : null,
            stages: [...document.querySelectorAll('[data-stage-motion]')].map(element => ({
                motion: element.dataset.stageMotion,
                transform: getComputedStyle(element).transform,
                opacity: getComputedStyle(element).opacity,
                rectangle: rectangle(element)
            })),
            animations: document.getAnimations().map(animation => ({state: animation.playState, time: animation.currentTime})),
            loading: [...document.querySelectorAll('[role="status"]')].some(element =>
                visible(element) && /Loading vocabulary|Preparing your selected vocabulary/.test(element.textContent))
        });
        if (trace.release && trace.autoRelease && ++trace.heldFrames >= 30) {
            const release = trace.release;
            trace.release = null;
            trace.released = true;
            release();
        }
    }
    requestAnimationFrame(sample);
}
requestAnimationFrame(sample);

})();
