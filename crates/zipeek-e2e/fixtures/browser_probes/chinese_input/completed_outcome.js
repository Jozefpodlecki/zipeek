
const id = location.hash.match(/\/practice\/session\/([^/?]+)/)?.[1];
if (!id) throw new Error('Missing current Practice session');
const saved = JSON.parse(localStorage.getItem('zipeek.practice.session.v1.' + id));
return saved.steps[saved.current - 1].outcome;
