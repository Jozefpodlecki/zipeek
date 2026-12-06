const expected = arguments[0];
const done = arguments[arguments.length - 1];
const id = location.hash.split("/").pop();
const prefix = `zipeek.practice.observation.v1.${id}:`;
const sessionKey = `zipeek.practice.session.v1.${id}`;
(async () => {
    const deadline = Date.now() + 10000;
    while (Date.now() < deadline) {
        const observations = Object.keys(localStorage).filter(key => key.startsWith(prefix));
        if (localStorage.getItem(sessionKey) === null && observations.length === expected) {
            done(true);
            return;
        }
        await new Promise(resolve => setTimeout(resolve, 50));
    }
    done(false);
})().catch(() => done(false));
