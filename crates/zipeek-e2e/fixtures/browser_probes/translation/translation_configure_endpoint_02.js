
const settings = JSON.parse(localStorage.getItem('zipeek.preferences.v1'));
return {url: settings.ai_url, model: settings.ai_model};
