
        const match = location.hash.match(/practice\/session\/([^/?]+)/);
        if (!match) throw new Error('Missing session route');
        return JSON.parse(localStorage.getItem('zipeek.practice.session.v1.' + match[1])).current;
    