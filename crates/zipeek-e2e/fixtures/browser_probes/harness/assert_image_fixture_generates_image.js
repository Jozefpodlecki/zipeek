
    const url = arguments[0];
    const done = arguments[arguments.length - 1];
    const deadline = Date.now() + 10000;
    async function run() {
        const submission = await fetch(`${url}/v1/images`, {
            method: 'POST',
            headers: {'Content-Type': 'application/json'},
            body: JSON.stringify({
                prompt: 'A blue teapot beside a wooden chair',
                width: 256,
                height: 256
            })
        });
        if (submission.status !== 202) return false;
        const job = await submission.json();
        if (!/^[0-9a-f-]{36}$/.test(job.id)) return false;
        while (Date.now() < deadline) {
            const result = await fetch(`${url}/v1/jobs/${job.id}`);
            if (!result.ok) return false;
            const current = await result.json();
            if (current.id !== job.id || current.status === 'failed') return false;
            if (current.status === 'completed') {
                if (current.image_url !== `/v1/images/${job.id}`) return false;
                const image = await fetch(`${url}${current.image_url}`);
                return image.ok &&
                    image.headers.get('Content-Type')?.startsWith('image/svg+xml') &&
                    (await image.text()).includes('A blue teapot');
            }
            await new Promise(resolve => setTimeout(resolve, 100));
        }
        return false;
    }
    run().then(done).catch(() => done(false));
