const id = location.hash.split("/").pop();
const prefix = `zipeek.practice.observation.v1.${id}:`;
const keys = Object.keys(localStorage).filter(key => key.startsWith(prefix));
if (keys.length !== 1) return false;
localStorage.removeItem(keys[0]);
return true;
