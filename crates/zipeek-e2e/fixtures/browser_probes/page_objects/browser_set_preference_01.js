
const key = 'zipeek.preferences.v1';
const settings = JSON.parse(localStorage.getItem(key) || '{}');
settings[arguments[0]] = arguments[1];
localStorage.setItem(key, JSON.stringify(settings));
