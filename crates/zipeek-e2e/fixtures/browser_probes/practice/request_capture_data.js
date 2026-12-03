
const recorder = window.__zipeekE2eRecorder;
if (!recorder || recorder.state !== 'recording') throw new Error('No active capture');
recorder.requestData();
return window.__zipeekE2eTracks.bytes;
