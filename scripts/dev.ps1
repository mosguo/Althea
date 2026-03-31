Write-Host "Starting Althea development services..." -ForegroundColor Cyan
Write-Host "1. Start infrastructure" -ForegroundColor Yellow
Write-Host "   docker compose up -d" -ForegroundColor Gray
Write-Host "2. Start API" -ForegroundColor Yellow
Write-Host "   cargo run --manifest-path apps/api/Cargo.toml" -ForegroundColor Gray
Write-Host "3. Start Worker" -ForegroundColor Yellow
Write-Host "   cargo run --manifest-path apps/worker/Cargo.toml" -ForegroundColor Gray
Write-Host "4. Start Web" -ForegroundColor Yellow
Write-Host "   Set-Location apps/web; npm install; npm run dev" -ForegroundColor Gray
