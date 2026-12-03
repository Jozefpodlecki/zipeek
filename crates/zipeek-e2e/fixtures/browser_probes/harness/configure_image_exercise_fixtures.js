
    const key = 'zipeek.preferences.v1';
    try {
        const settings = JSON.parse(localStorage.getItem(key) || '{}');
        if (!settings || typeof settings !== 'object' || Array.isArray(settings)) {
            return false;
        }
        settings.image_server_url = arguments[0];
        settings.ai_url = arguments[1];
        settings.ai_model = 'fixture-model';
        localStorage.setItem(key, JSON.stringify(settings));
        return true;
    } catch (_) {
        return false;
    }
