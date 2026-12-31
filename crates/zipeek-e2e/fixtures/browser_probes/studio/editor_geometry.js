const done = arguments[arguments.length - 1];
requestAnimationFrame(() => requestAnimationFrame(() => {
    const editor = document.querySelector('#write-hanzi-search');
    const rect = editor.getBoundingClientRect();
    done({wrapped: rect.height > 60, overflow: document.documentElement.scrollWidth > innerWidth + 1, pageOverflow: document.documentElement.scrollHeight > innerHeight + 1});
}));
