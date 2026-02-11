const http = require('http');
const fs = require('fs');
const path = require('path');

const port = 8080;
const root = process.cwd();

const server = http.createServer((req, res) => {
    let filePath = req.url === '/' ? '/3d_tic_tac_toe.html' : req.url;
    filePath = path.join(root, filePath);
    
    console.log(`Request: ${req.url} -> ${filePath}`);
    
    fs.readFile(filePath, (err, data) => {
        if (err) {
            res.writeHead(404, { 'Content-Type': 'text/plain' });
            res.end(`File not found: ${req.url}`);
            return;
        }
        
        // Set MIME types
        const ext = path.extname(filePath);
        let contentType = 'application/octet-stream';
        
        switch (ext) {
            case '.html': contentType = 'text/html'; break;
            case '.js': contentType = 'application/javascript'; break;
            case '.wasm': contentType = 'application/wasm'; break;
            case '.css': contentType = 'text/css'; break;
        }
        
        res.writeHead(200, { 'Content-Type': contentType });
        res.end(data);
    });
});

server.listen(port, () => {
    console.log(`Server running at http://localhost:${port}/`);
    console.log('Press Ctrl+C to stop');
});

// Handle Ctrl+C gracefully
process.on('SIGINT', () => {
    console.log('\nShutting down server...');
    server.close(() => {
        console.log('Server stopped');
        process.exit(0);
    });
});
