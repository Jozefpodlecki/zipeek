
const key=Object.keys(localStorage).find(key=>key.startsWith('zipeek.practice.session.v1.'));
const value=JSON.parse(localStorage.getItem(key));
return {current:value.current, steps:value.steps.length, endless:value.session_mode === "endless",
    verdict:value.steps[0].outcome.assessed.verdict};
