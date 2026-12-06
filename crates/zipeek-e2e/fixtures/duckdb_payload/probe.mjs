// Disposable in-memory probe for the pinned base worker protocol. No personal DB or OPFS path.
// The raw RPC protocol is intentional: the uploaded worker can be tested without the
// application or a separately installed Apache Arrow JS package.
const SIZES = [64, 128, 256, 512, 768, 1024, 1280, 2048];
const LIMIT = 256 * 1024;
const FRAGMENT = 32 * 1024;
const encoder = new TextEncoder();
const bytes = values => encoder.encode(JSON.stringify(values)).byteLength;

async function withWorker(vendor, operation) {
    const worker = new Worker(new URL('duckdb-browser-base.worker.js', vendor));
    let sequence = 0;
    function rpc(type, data, transfer = []) {
        return new Promise((resolve, reject) => {
            const messageId = ++sequence;
            const timer = setTimeout(() => finish(new Error(`Timeout: ${type}`)), 20000);
            function finish(error, value) {
                clearTimeout(timer);
                worker.removeEventListener('message', onMessage);
                worker.removeEventListener('error', onError);
                if (error) reject(error); else resolve(value);
            }
            function onMessage(event) {
                const response = event.data;
                if (response.requestId !== messageId || response.type === 'LOG' || response.type === 'INSTANTIATE_PROGRESS' || response.type === 'PROGRESS_UPDATE') return;
                if (response.type === 'ERROR') finish(new Error(response.data.message));
                else finish(null, response.data);
            }
            function onError(event) { finish(new Error(event.message || 'Worker error')); }
            worker.addEventListener('message', onMessage);
            worker.addEventListener('error', onError);
            try { worker.postMessage({messageId, type, data}, transfer); }
            catch (error) { finish(error); }
        });
    }
    try {
        await rpc('INSTANTIATE', [new URL('duckdb-base.wasm', vendor).href, null]);
        const version = await rpc('GET_VERSION', null);
        await rpc('OPEN', {path: ':memory:'});
        const conn = await rpc('CONNECT', null);
        const query = sql => rpc('RUN_QUERY', [conn, sql]);
        async function prepared(sql, parameters) {
            const statement = await rpc('CREATE_PREPARED', [conn, sql]);
            // A fatal trap leaves the instance unusable; the outer finally terminates it.
            const result = await rpc('RUN_PREPARED', [conn, statement, parameters]);
            await rpc('CLOSE_PREPARED', [conn, statement]);
            return result;
        }
        await query('CREATE TABLE payload_test (payload VARCHAR)');
        await operation({rpc, conn, query, prepared});
        await rpc('DISCONNECT', conn);
        return version;
    } finally {
        worker.terminate();
    }
}

async function fragmented({query, prepared}, payload) {
    await query('BEGIN TRANSACTION');
    await prepared('CREATE TEMP TABLE zipeek_payload_fragments (slot INTEGER, part INTEGER, fragment VARCHAR NOT NULL)', []);
    let part = 0;
    let group = [];
    let text = '';
    let textBytes = 0;
    async function flushGroup() {
        if (!group.length) return;
        if (bytes(group) > LIMIT) throw new Error('Fragment budget exceeded');
        const placeholders = Array(group.length / 3).fill('(?, ?, ?)').join(', ');
        await prepared(`INSERT INTO zipeek_payload_fragments VALUES ${placeholders}`, group);
        group = [];
    }
    async function appendFragment() {
        if (!text) return;
        const row = [0, part++, text];
        if (group.length && bytes([...group, ...row]) > LIMIT) await flushGroup();
        group.push(...row);
        text = '';
        textBytes = 0;
    }
    for (const character of payload) {
        const size = encoder.encode(character).byteLength;
        if (textBytes + size > FRAGMENT) await appendFragment();
        text += character;
        textBytes += size;
    }
    await appendFragment();
    await flushGroup();
    await prepared("INSERT INTO payload_test VALUES ((SELECT string_agg(fragment, '' ORDER BY part) FROM zipeek_payload_fragments WHERE slot = 0))", []);
    await prepared('DROP TABLE zipeek_payload_fragments', []);
    await query('COMMIT');
}

async function arrow({rpc, conn, query}, expression) {
    // Obtain a binary IPC stream using DuckDB's own streaming query interface.
    // This exercises the same native binary ingest RPC used by insertArrowFromIPCStream.
    let header = await rpc('START_PENDING_QUERY', [conn, `SELECT ${expression} AS payload`, true]);
    while (header === null) header = await rpc('POLL_PENDING_QUERY', conn);
    const chunks = [header];
    while (true) {
        const chunk = await rpc('FETCH_QUERY_RESULTS', conn);
        if (!chunk || !chunk.length) break;
        chunks.push(chunk);
    }
    // DuckDB sends IPC schema and record-batch messages separately; terminate the stream.
    chunks.push(new Uint8Array([255,255,255,255,0,0,0,0]));
    const ipc = new Uint8Array(chunks.reduce((n, chunk) => n + chunk.length, 0));
    let offset = 0;
    for (const chunk of chunks) { ipc.set(chunk, offset); offset += chunk.length; }
    await query('BEGIN TRANSACTION');
    await rpc('INSERT_ARROW_FROM_IPC_STREAM', [conn, ipc, {name: 'payload_test', create: false}], [ipc.buffer]);
    await query('COMMIT');
}

export async function runPayloadProbe(vendor) {
    const results = [];
    for (const kib of SIZES) {
        // Include escaping and non-ASCII characters, with exactly kib * 1024 UTF-8 bytes.
        const unit = '猫"\\\n';
        const repeats = Math.floor(kib * 1024 / 6);
        const tail = kib * 1024 - repeats * 6;
        const payload = unit.repeat(repeats) + 'x'.repeat(tail);
        const expression = `repeat(chr(29483)||chr(34)||chr(92)||chr(10), ${repeats}) || repeat('x', ${tail})`;
        for (const mode of ['prepared', 'fragments', 'arrow']) {
            const row = {kib, mode, rawBytes: encoder.encode(payload).byteLength, parameterJsonBytes: bytes([payload])};
            const start = performance.now();
            try {
                row.engine = await withWorker(vendor, async api => {
                    if (mode === 'prepared') await api.prepared('INSERT INTO payload_test VALUES (?)', [payload]);
                    else if (mode === 'fragments') await fragmented(api, payload);
                    else await arrow(api, expression);
                    // Server-side equality verifies the whole string, not just length.
                    await api.query(`SELECT CASE WHEN count(*) = 1 AND bool_and(payload = (${expression})) THEN 1 ELSE error('Payload round trip mismatch') END FROM payload_test`);
                });
                row.ok = true;
            } catch (error) { row.ok = false; row.error = String(error); }
            row.elapsedMs = Math.round(performance.now() - start);
            results.push(row);
            console.info('DuckDB payload probe', JSON.stringify(row));
        }
    }
    return results;
}
