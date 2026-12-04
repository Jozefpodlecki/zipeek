const done = arguments[arguments.length - 1];
(async () => {
    const root = await navigator.storage.getDirectory();
    const handle = await root.getFileHandle('zipeek-learning-snapshot-v1.json', { create: true });
    const stream = await handle.createWritable();
    await stream.write('x'.repeat(2 * 1024 * 1024 + 1));
    await stream.close();
    const original = File.prototype.arrayBuffer;
    window.snapshotByteReads = 0;
    File.prototype.arrayBuffer = function () {
        if (this.name === 'zipeek-learning-snapshot-v1.json') window.snapshotByteReads++;
        return original.call(this);
    };
    done(true);
})().catch(error => done(String(error)));
