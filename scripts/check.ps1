Write-Host "Running Althea verification commands..." -ForegroundColor Cyan
cargo fmt --all
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo build --manifest-path apps/api/Cargo.toml
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo build --manifest-path apps/worker/Cargo.toml
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "Web verification commands:" -ForegroundColor Yellow
Write-Host "Set-Location apps/web; npm install; npm run build" -ForegroundColor Gray
