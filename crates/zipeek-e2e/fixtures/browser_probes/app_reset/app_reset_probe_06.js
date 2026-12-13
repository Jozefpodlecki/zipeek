
        if (location.hash === '#/reset-app') {
        window.__TAURI_OS_PLUGIN_INTERNALS__ = { platform: "windows" };
        window.__TAURI__ = {core: {
            isTauri: () => true,
            invoke: async (command, args) => {
                if (command === 'load') return;
                if (command === 'personal_data_reset') {
                    if (args.confirmed !== true) throw new Error('Missing reset confirmation');
                    const count = Number(sessionStorage.getItem('reset-fixture.native-calls') || '0') + 1;
                    sessionStorage.setItem('reset-fixture.native-calls', String(count));
                    if (localStorage.getItem('reset-fixture.fail-native') === '1') throw {kind:'operation', details:'Native reset fixture failure'};
                    return;
                }
                if (command === 'database_open') throw {kind:'operation',details:'Dictionary is outside this fixture'};
                return {service:'ai',phase:'stopped',running:false,healthy:false,owned:false,message:'fixture'};
            }
        }};
        }
    