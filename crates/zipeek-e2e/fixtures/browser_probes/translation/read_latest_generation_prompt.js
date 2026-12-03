
const url = arguments[0];
const done = arguments[arguments.length - 1];
fetch(url)
    .then(response => response.json())
    .then(payload => {
        const generations = payload.records.filter(record => record.kind === 'generation');
        const last = generations[generations.length - 1];
        done(last.messages.find(message => message.role === 'user').content);
    })
    .catch(error => done(String(error)));
