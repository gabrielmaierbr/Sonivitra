# Compara duas pastas de fotos de capture.ps1. Para cada imagem: a parte dos
# pixels que mudou; com mudança, grava <nome>-diff.png (mudanças em vermelho).
# Imagens com algo que anda pelo relógio (capa girando, brilho pulsando) ou
# com o fundo da área de trabalho atrás: a diferença sai como "varia", para
# conferir a olho pelo <nome>-diff.png.
param([string]$Before, [string]$After, [string]$Heat,
      [string[]]$Varies = @("presets-1", "presets-3", "presets-4", "lyrics-glow-0", "island-bubble-closed-0"),
      # Abaixo disso é ruído de borda (suavização), não mudança.
      [double]$Noise = 0.05)
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type -ReferencedAssemblies System.Drawing, System.Windows.Forms -Path (Join-Path $PSScriptRoot "helper.cs")
if ($Heat) { New-Item -ItemType Directory -Force $Heat | Out-Null }
$bad = 0
foreach ($f in Get-ChildItem $Before -Filter *.png) {
  $other = Join-Path $After $f.Name
  if (-not (Test-Path $other)) { "FALTA   $($f.Name)"; $bad++; continue }
  $h = if ($Heat) { Join-Path $Heat ($f.BaseName + "-diff.png") } else { $null }
  $d = [VisualCheck]::Diff($f.FullName, $other, $h)
  if ($d -lt 0 -and $Varies -contains $f.BaseName) { "TAMANHO $($f.Name) (varia)" }
  elseif ($d -lt 0) { "TAMANHO $($f.Name)"; $bad++ }
  elseif ($d -gt 0 -and $Varies -contains $f.BaseName) { "{0,6:N2}% {1} (varia)" -f $d, $f.Name }
  elseif ($d -gt $Noise) { "{0,6:N2}% {1}" -f $d, $f.Name; $bad++ }
}
foreach ($f in Get-ChildItem $After -Filter *.png) {
  if (-not (Test-Path (Join-Path $Before $f.Name))) { "NOVA    $($f.Name)"; $bad++ }
}
"diferenças: $bad"
