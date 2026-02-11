$port = 8080
$root = Get-Location

$listener = New-Object System.Net.HttpListener
$listener.Prefixes.Add("http://localhost:$port/")
$listener.Start()

Write-Host "Server running at http://localhost:$port/"
Write-Host "Press Ctrl+C to stop"

# Set up Ctrl+C handler
$null = Register-EngineEvent PowerShell.Exiting -Action { 
    Write-Host "`nShutting down server..." 
    $listener.Stop() 
    exit 
}

try {
    while ($listener.IsListening) {
        try {
            Write-Host "Waiting for request..."
            $context = $listener.GetContext()
            $request = $context.Request
            $response = $context.Response
            
            $url = $request.Url.LocalPath
            $filePath = Join-Path $root $url.TrimStart('/')
            
            if ($url -eq "/") {
                $filePath = Join-Path $root "3d_tic_tac_toe.html"
            }
            
            Write-Host "Request: $url -> $filePath"
            
            if (Test-Path $filePath -PathType Leaf) {
                $content = [System.IO.File]::ReadAllBytes($filePath)
                $response.ContentLength64 = $content.Length
                
                # Set MIME types
                $extension = [System.IO.Path]::GetExtension($filePath)
                switch ($extension) {
                    ".html" { $response.ContentType = "text/html" }
                    ".js" { $response.ContentType = "application/javascript" }
                    ".wasm" { $response.ContentType = "application/wasm" }
                    ".css" { $response.ContentType = "text/css" }
                    default { $response.ContentType = "application/octet-stream" }
                }
                
                $response.OutputStream.Write($content, 0, $content.Length)
                Write-Host "Response sent successfully"
            } else {
                $response.StatusCode = 404
                $notFound = [System.Text.Encoding]::UTF8.GetBytes("File not found: $url")
                $response.OutputStream.Write($notFound, 0, $notFound.Length)
                Write-Host "404 - File not found: $url"
            }
            
            $response.Close()
            Write-Host "Request completed, waiting for next request..."
            
        } catch [System.Net.HttpListenerException] {
            Write-Host "Listener exception: $($_.Exception.Message)"
            # This exception is thrown when the listener is stopped
            break
        } catch {
            Write-Host "Unexpected error: $($_.Exception.Message)"
            # Continue serving other requests even if one fails
            continue
        }
    }
} finally {
    Write-Host "`nShutting down server..."
    $listener.Stop()
}
