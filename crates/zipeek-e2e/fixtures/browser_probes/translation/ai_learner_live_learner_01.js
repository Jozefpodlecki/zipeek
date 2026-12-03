
const key=Object.keys(localStorage).find(key=>key.startsWith('zipeek.practice.session.v1.'));
const session=JSON.parse(localStorage.getItem(key));
return {current:session.current, outcome:session.steps[0].outcome, direction:session.exercise_configurations['sentence-translation'].settings.direction};
