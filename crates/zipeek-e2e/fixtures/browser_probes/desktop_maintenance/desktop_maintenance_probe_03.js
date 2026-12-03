
        window.exportFixture = {downloads: []};
        const create = URL.createObjectURL.bind(URL);
        URL.createObjectURL = blob => { window.exportFixture.blob = blob; return create(blob); };
        const click = HTMLAnchorElement.prototype.click;
        HTMLAnchorElement.prototype.click = function() {
            if (this.download) { window.exportFixture.downloads.push(this.download); return; }
            return click.call(this);
        };
    