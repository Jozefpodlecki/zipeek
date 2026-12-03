
const events = JSON.parse(sessionStorage.getItem('zipeek.e2e.speech.events.v1') || '[]');
return events.some(x => x.event === 'speak' && x.language === 'zh-CN' && x.text.length > 0);
