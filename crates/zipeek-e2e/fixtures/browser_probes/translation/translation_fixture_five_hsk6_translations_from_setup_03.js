
const key=Object.keys(localStorage).find(key=>key.startsWith('zipeek.practice.session.v1.'));
return JSON.parse(localStorage.getItem(key)).current;
