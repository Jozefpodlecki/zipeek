
        const done = arguments[arguments.length - 1];
        (async () => {
            const root = await navigator.storage.getDirectory();
            const names = [];
            for await (const name of root.keys()) names.push(name);
            const removed = !names.some(name => name.startsWith('zipeek-') || name.startsWith('zipeek.'));
            const cleared = [localStorage, sessionStorage].every(storage => !Object.keys(storage).some(key => (key.startsWith('zipeek.') || key === 'RUST_LOG') && key !== 'zipeek.e2e.settings.v1'));
            return removed && cleared && names.includes('reset-fixture-unrelated.txt') && localStorage.getItem('reset-fixture.unrelated') === 'keep' && sessionStorage.getItem('reset-fixture.unrelated') === 'keep' && location.hash === '#/';
        })().then(done, error => done(String(error)));
    