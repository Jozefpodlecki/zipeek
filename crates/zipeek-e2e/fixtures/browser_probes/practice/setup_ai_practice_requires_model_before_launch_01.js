
const key='zipeek.preferences.v1';
const config=JSON.parse(localStorage.getItem(key)||'{}');
delete config.ai_model;
localStorage.setItem(key,JSON.stringify(config));
