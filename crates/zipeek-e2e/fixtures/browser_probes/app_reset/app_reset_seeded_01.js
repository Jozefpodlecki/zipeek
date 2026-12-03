
        const done = arguments[arguments.length - 1];
        (async () => {
            localStorage.setItem('zipeek.preferences.v1', '{}');
            localStorage.setItem('zipeek.reset.fixture', 'private');
            localStorage.setItem('zipeek.courses.progress.v1', '{}');
            localStorage.setItem('reset-fixture.unrelated', 'keep');
            sessionStorage.setItem('zipeek.reset.session', 'private');
            sessionStorage.setItem('reset-fixture.unrelated', 'keep');
            const root = await navigator.storage.getDirectory();
            for (const name of ['zipeek-personal-learning-v1.duckdb', 'zipeek-learning-snapshot-v1.json', 'reset-fixture-unrelated.txt']) {
                const handle = await root.getFileHandle(name, {create:true});
                const stream = await handle.createWritable();
                await stream.write(name);
                await stream.close();
            }
        })().then(() => done(true), error => done(String(error)));
    