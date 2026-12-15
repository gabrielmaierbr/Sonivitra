# Fotografa os cenÃ¡rios gerados por `visual_configs` (presets, efeitos de
# letra, ilha, barra) e, com -Settings, as pÃ¡ginas da central.
# O programa roda em demonstraÃ§Ã£o parada no tempo (`--demo-at`), entÃ£o as
# fotos de duas versÃµes podem ser comparadas com compare.ps1.
# Uso: capture.ps1 -Exe <Sonivitra.exe> -Configs <pasta> -Out <pasta> [-Settings]
param([string]$Exe, [string]$Configs, [string]$Out, [int]$At = 5700, [switch]$Settings,
      # Opções a mais para o programa (ex.: "--preview-appearance light").
      [string]$Extra = "",
      [System.Collections.IDictionary]$NavPages = [ordered]@{
        # Primeiro widget da lista (abre a pÃ¡gina dele), depois a navegaÃ§Ã£o.
        # Com trÃªs nÃºmeros, sÃ³ rola a pÃ¡gina atual (o terceiro Ã© quantas
        # voltas da roda; negativo = para baixo).
        "widget" = @(535, 177); "widget-end" = @(700, 400, -60)
        "island" = @(100, 112); "island-mid" = @(700, 400, -22); "lyrics" = @(100, 152)
        "hotkeys" = @(100, 192); "general" = @(100, 232); "about" = @(100, 642) })
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type -ReferencedAssemblies System.Drawing, System.Windows.Forms -Path (Join-Path $PSScriptRoot "helper.cs")
[VisualCheck]::SetProcessDPIAware() | Out-Null
New-Item -ItemType Directory -Force $Out | Out-Null
foreach ($dir in Get-ChildItem -Directory $Configs | Where-Object Name -ne "settings") {
  $cfg = Join-Path $dir.FullName "config.toml"
  $p = Start-Process -FilePath $Exe -ArgumentList "--config `"$cfg`" --demo-at $At --seconds 8 $Extra" -PassThru -WindowStyle Hidden
  Start-Sleep -Milliseconds 3500
  [VisualCheck]::Windows($p.Id) | Out-Null
  $n = [VisualCheck]::Shoot((Join-Path $Out $dir.Name))
  "$($dir.Name): $n janela(s)"
  $p.WaitForExit(10000) | Out-Null
}
if ($Settings) {
  $cfg = Join-Path $Configs "settings\config.toml"
  $p = Start-Process -FilePath $Exe -ArgumentList "--config `"$cfg`" --demo-at $At --settings --seconds 40 $Extra" -PassThru
  Start-Sleep -Milliseconds 3500
  # PÃ¡ginas pela navegaÃ§Ã£o Ã  esquerda (x, y em DIP da Ã¡rea cliente).
  $pages = [ordered]@{ "widgets" = $null }
  foreach ($k in $NavPages.Keys) { $pages[$k] = $NavPages[$k] }
  foreach ($name in $pages.Keys) {
    $spot = $pages[$name]
    if ($spot -and $spot.Count -eq 4) {
      # Quatro números: (0, 0, largura, altura) muda o tamanho da janela.
      [VisualCheck]::SizeSettings($p.Id, $spot[2], $spot[3]) | Out-Null; Start-Sleep -Milliseconds 1800
    } elseif ($spot -and $spot.Count -ge 3) {
      [VisualCheck]::WheelSettings($p.Id, $spot[0], $spot[1], $spot[2]) | Out-Null; Start-Sleep -Milliseconds 1800
    } elseif ($spot) { [VisualCheck]::ClickSettings($p.Id, $spot[0], $spot[1]) | Out-Null; Start-Sleep -Milliseconds 1800 }
    if ([VisualCheck]::ShootSettings($p.Id, (Join-Path $Out "settings-$name.png"))) { "settings-$($name): ok" }
  }
  Stop-Process -Id $p.Id -ErrorAction SilentlyContinue
}
