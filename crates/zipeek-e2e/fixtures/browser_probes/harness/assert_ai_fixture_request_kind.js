
    const url = arguments[0];
    const kind = arguments[1];
    const done = arguments[arguments.length - 1];
    fetch(url, {cache: 'no-store'})
        .then(response => response.ok ? response.json() : null)
        .then(data => done(Array.isArray(data?.records) &&
            data.records.some(record => record.kind === kind)))
        .catch(() => done(false));
