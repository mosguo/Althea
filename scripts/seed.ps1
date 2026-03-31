param(
    [string]$DatabaseUrl = "postgres://postgres:postgres@127.0.0.1:5432/althea"
)

$seedFiles = Get-ChildItem -LiteralPath "database/seeds" -Filter "*.sql" | Sort-Object Name

if ($seedFiles.Count -eq 0) {
    Write-Host "No seed files found." -ForegroundColor Yellow
    exit 0
}

Write-Host "Seed files prepared for Althea:" -ForegroundColor Cyan
Write-Host "Database URL: $DatabaseUrl" -ForegroundColor Gray
$seedFiles | ForEach-Object {
    Write-Host " - $($_.Name)" -ForegroundColor Gray
}

Write-Host "Apply them with psql or your preferred SQL runner." -ForegroundColor Yellow
