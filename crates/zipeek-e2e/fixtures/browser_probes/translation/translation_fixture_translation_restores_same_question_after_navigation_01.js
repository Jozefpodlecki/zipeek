
const key=Object.keys(localStorage).find(key=>key.startsWith('zipeek.practice.session.v1.'));
const value=JSON.parse(localStorage.getItem(key));
return {current:value.current, direction:value.exercise_configurations['sentence-translation'].settings.direction, ready:value.steps[0].readiness,
    generated:value.steps[0].generated_instance!==null};
