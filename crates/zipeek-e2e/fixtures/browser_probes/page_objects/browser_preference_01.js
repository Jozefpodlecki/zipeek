
const settings = JSON.parse(localStorage.getItem('zipeek.preferences.v1') || '{}');
return settings[arguments[0]] ?? null;
