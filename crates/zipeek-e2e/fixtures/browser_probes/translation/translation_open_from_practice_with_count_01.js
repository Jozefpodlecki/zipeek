
const keys=Object.keys(localStorage).filter(key=>key.startsWith('zipeek.practice.session.v1.'));
return keys.map(key=>JSON.parse(localStorage.getItem(key)));
