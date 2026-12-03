
        const invoke = window.__TAURI__.core.invoke;
        window.exportFixture = {requests:[],revealed:[],fail:false,health:{state:'reachable',models:['fixture-model']}};
        window.__TAURI__.core.invoke = async (command,args) => {
            if(command==='database_query' && JSON.stringify(args).includes('export-fixture')) return [{value:'export-fixture'}];
            if(command==='export_dictionary_query') {
                exportFixture.requests.push(args.request);
                await new Promise(resolve=>setTimeout(resolve,600));
                if(exportFixture.fail) throw {kind:'write',details:'Fixture disk failure'};
                const filename=args.request.filename_stem+'.'+args.request.format;
                return {filename,path:'C:/Downloads/'+filename};
            }
            if(command==='reveal_export') {exportFixture.revealed.push(args.path);return;}
            if(command==='ai_probe') return exportFixture.health;
            return invoke(command,args);
        };
    