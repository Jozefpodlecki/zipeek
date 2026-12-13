(() => {
    const invoke = window.__TAURI__.core.invoke;
    const fixture = { commands: [], resolve: null, reject: null };
    window.hostReadinessFixture = fixture;
    window.__TAURI__.core.invoke = async (command, args) => {
        fixture.commands.push(command);
        if (command !== 'load') return invoke(command, args);
        return new Promise((resolve, reject) => {
            fixture.resolve = resolve;
            fixture.reject = reject;
            document.documentElement.setAttribute('data-e2e-host-readiness', 'waiting');
        });
    };
})();
