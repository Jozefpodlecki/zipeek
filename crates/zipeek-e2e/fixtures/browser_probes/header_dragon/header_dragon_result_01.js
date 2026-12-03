
        const done = arguments[arguments.length - 1];
        const header = document.querySelector('[data-component="app-header"]');
        const trigger = document.querySelector('[data-learning-dragon] button');
        const art = trigger?.querySelector('svg[data-header-dragon-art]');
        const raster = art?.querySelector('image');
        if (!header || !trigger || !art || !raster) return done({error:'Missing dragon header'});
        const source = raster.getAttribute('href');
        const image = new Image();
        image.onload = () => {
            const h = header.getBoundingClientRect(), t = trigger.getBoundingClientRect();
            const brand = header.querySelector('[data-brand-link]').getBoundingClientRect();
            const theme = header.querySelector('[data-theme-toggle]').getBoundingClientRect();
            const menu = header.querySelector('[data-drawer-toggle]').getBoundingClientRect();
            const matrix = raster.getScreenCTM();
            const head = new DOMPoint(180,350).matrixTransform(matrix);
            const r = art.getBoundingClientRect(), view = art.viewBox.baseVal;
            done({
                source, imageWidth:image.naturalWidth, imageHeight:image.naturalHeight,
                headerHeight:h.height, triggerWidth:t.width, artWidth:r.width,
                isotropic: Math.abs(matrix.a-matrix.d)<0.000001 && Math.abs(matrix.b)<0.000001 && Math.abs(matrix.c)<0.000001,
                naturalRatio: Math.abs(r.width/r.height-view.width/view.height)<0.001,
                separate: brand.right<=t.left && t.right<=theme.left && menu.right<=brand.left,
                headVisible: head.x>=t.left && head.x<=t.right && head.y>=t.top && head.y<=t.bottom,
                inViewport: t.left>=0 && theme.right<=innerWidth && menu.left>=0,
                noOverflow: document.documentElement.scrollWidth<=innerWidth,
                theme: document.documentElement.getAttribute('data-theme')
            });
        };
        image.onerror = () => done({error:'Dragon asset did not load',source});
        image.src = source;
    