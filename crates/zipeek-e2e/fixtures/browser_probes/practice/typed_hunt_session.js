const id = location.hash.split("/").pop();
const session = JSON.parse(localStorage.getItem(`zipeek.practice.session.v1.${id}`));
return /^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/.test(id)
    && session?.id === id
    && session.vocabulary?.source?.startsWith("filters:3.1,3.2|")
    && !Object.hasOwn(session.vocabulary, "difficulty")
    && session.exercise_configurations?.["character-hunt"]?.settings?.difficulty === "easy";
