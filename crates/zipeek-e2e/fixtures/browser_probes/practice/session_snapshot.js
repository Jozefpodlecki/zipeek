const id = location.hash.split("/").pop();
const session = JSON.parse(localStorage.getItem(`zipeek.practice.session.v1.${id}`));
const prefix = `zipeek.practice.observation.v1.${id}:`;
const observations = Object.keys(localStorage).filter(key => key.startsWith(prefix));
return {
    current: session?.current ?? null,
    revision: session?.revision ?? null,
    observations: observations.length,
};
