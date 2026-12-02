const done = arguments[arguments.length - 1];
        (async () => {
            const bridge = await import(new URL('__e2e/bridge.mjs', document.baseURI));
            const handle = await bridge.openDatabase();
            try {
                const rows = await bridge.queryDatabase(handle, 'SELECT * FROM lexical_entries ORDER BY id ASC', []);
                const selected = await bridge.queryDatabase(handle, 'SELECT id FROM lexical_entries WHERE id = ?', [rows[0].id]);
                let readOnly = false;
                try { await bridge.queryDatabase(handle, 'DELETE FROM lexical_entries WHERE id=1', []); }
                catch (error) { readOnly = /read.only/i.test(error.message); }
                done({ok: rows.length > 0 && Object.keys(rows[0]).length === 16 && rows.every(row => row.id > 0 && row.hanzi_count <= row.character_count) && new Set(rows.map(row => row.id)).size === rows.length && selected[0].id === rows[0].id && readOnly});
            } finally { await bridge.closeDatabase(handle); }
        })().catch(error => done({ok: false, error: String(error)}));
