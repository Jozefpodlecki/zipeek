
    const url = arguments[0];
    const done = arguments[arguments.length - 1];
    fetch(`${url}/health`)
        .then(response => response.ok ? response.json() : null)
        .then(payload => done(payload?.status === 'ok' && payload.backend === 'placeholder'))
        .catch(() => done(false));
