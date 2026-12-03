
            const done = arguments[arguments.length - 1];
            const format = arguments[0];
            exportFixture.blob.text().then(text => done(
                exportFixture.downloads.at(-1).endsWith('.' + format) &&
                (format === 'json' ? JSON.parse(text)[0].value === 'export-fixture' : text.includes('"export-fixture"'))
            ), () => done(false));
        