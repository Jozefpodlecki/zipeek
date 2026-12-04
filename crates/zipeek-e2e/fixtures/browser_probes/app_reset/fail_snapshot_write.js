window.snapshotAbortCount = 0;
const originalAbort = FileSystemWritableFileStream.prototype.abort;
FileSystemWritableFileStream.prototype.write = function () {
    return Promise.reject(new DOMException('Snapshot write fixture failure', 'QuotaExceededError'));
};
FileSystemWritableFileStream.prototype.abort = function () {
    window.snapshotAbortCount++;
    return originalAbort.call(this);
};
