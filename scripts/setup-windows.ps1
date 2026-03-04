$ErrorActionPreference = "Stop"

Write-Host "Checking node/pnpm on Windows..."
node -v
pnpm -v

Write-Host "Install Android Studio + emulator manually if not already installed."
Write-Host "Then run: pnpm --filter @lvlup/mobile dev"