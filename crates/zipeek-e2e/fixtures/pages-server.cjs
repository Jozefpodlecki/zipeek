const http = require('node:http');
const https = require('node:https');
const {createHash, X509Certificate} = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');

const [distArg, portArg, prefix = '', repoArg, keyArg, certArg, pinArg] = process.argv.slice(2);
const officialOrigin = Boolean(keyArg && certArg && pinArg);
const dist = path.resolve(distArg);
const repo = path.resolve(repoArg);
const types = {'.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.wasm': 'application/wasm', '.css': 'text/css', '.webp': 'image/webp', '.svg': 'image/svg+xml', '.json': 'application/json'};

const handleRequest = (request, response) => {
    try {
        if (officialOrigin && !['jozefpodlecki.dev', 'jozefpodlecki.dev:443'].includes(request.headers.host)) {
            response.writeHead(421).end();
            return;
        }
        const pathname = decodeURIComponent(new URL(request.url, 'http://localhost').pathname);
        if (!pathname.startsWith(`${prefix}/`)) {
            response.writeHead(404).end();
            return;
        }
        const relative = pathname.slice(prefix.length + 1) || 'index.html';
        if (relative === '__e2e/official-origin.html' && officialOrigin) {
            response.writeHead(200, {'Content-Type': 'text/html', 'Cache-Control': 'no-store'});
            response.end('<html lang="en"><body><main data-e2e-official-origin>Local official Pages fixture</main></body></html>');
            return;
        }
        if (relative === '__e2e/adapter.html') {
            response.writeHead(200, {'Content-Type': 'text/html', 'Cache-Control': 'no-store'});
            response.end(`<html lang="en"><head><base href="${prefix}/"></head><body><h1>Database adapter fixture</h1></body></html>`);
            return;
        }
        const file = relative === '__e2e/bridge.mjs'
            ? path.join(repo, 'web/src/services/database/bridge.js')
            : path.resolve(dist, relative);
        if (relative !== '__e2e/bridge.mjs' && !file.startsWith(`${dist}${path.sep}`)) {
            response.writeHead(403).end();
            return;
        }
        fs.stat(file, (error, stat) => {
            if (error || !stat.isFile()) {
                response.writeHead(404).end();
                return;
            }
            response.writeHead(200, {'Content-Type': types[path.extname(file)] || 'application/octet-stream', 'Cache-Control': 'no-store'});
            fs.createReadStream(file).on('error', () => response.destroy()).pipe(response);
        });
    } catch (error) {
        console.error(error);
        response.writeHead(400).end();
    }
};

let server;
if (officialOrigin) {
    const key = fs.readFileSync(keyArg);
    const cert = fs.readFileSync(certArg);
    const publicKey = new X509Certificate(cert).publicKey.export({type: 'spki', format: 'der'});
    fs.writeFileSync(pinArg, createHash('sha256').update(publicKey).digest('base64'));
    server = https.createServer({key, cert}, handleRequest);
} else {
    server = http.createServer(handleRequest);
}
server.listen(Number(portArg), '127.0.0.1', () => console.log(`Serving ${dist} under ${prefix || '/'} on ${portArg}`));
