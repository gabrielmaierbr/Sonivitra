# Monta os dados de romanização que o programa baixa à parte, um ZIP por
# língua.
#
#   powershell -ExecutionPolicy Bypass -File scripts\romanization-packs.ps1
#
# Gera em target\romanization-packs\:
#   japanese.zip   UniDic 2.1.2 compilado pelo Lindera, com o aviso da licença
#   chinese.zip    CC-CEDICT compilado pelo Lindera, com o aviso da licença
#   korean.zip     tabela da Romanização Revisada (tools\romanization-packs\tables)
#   cyrillic.zip   tabelas do cirílico (tools\romanization-packs\tables)
# e mostra o SHA-256 e o tamanho de cada um, que vão em
# crates/update/src/packs.rs. Os ZIPs são anexados à release de etiqueta
# PACKS_TAG (pré-lançamento, para não virar a "versão mais nova").
#
# Também deixa tudo extraído em target\romanization\, que os testes da
# romanização usam.

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$cache = Join-Path $root 'target\lindera-cache'
$env:LINDERA_BUILD_DICTIONARY_CACHE_DIR = $cache
cargo build --release --locked --manifest-path tools\romanization-packs\Cargo.toml `
    --target-dir target\romanization-build
if ($LASTEXITCODE) { cargo build --release --manifest-path tools\romanization-packs\Cargo.toml `
        --target-dir target\romanization-build }
if ($LASTEXITCODE) { throw 'cargo build falhou' }

$out = Join-Path $root 'target\romanization-packs'
$dicts = Join-Path $root 'target\romanization'
foreach ($d in @($out, $dicts)) {
    if (Test-Path $d) { Remove-Item -Recurse -Force $d }
    New-Item -ItemType Directory -Force $d | Out-Null
}

$packs = @(
    @{ Key = 'japanese'; Dir = 'lindera-unidic'; License = 'UniDic.txt' },
    @{ Key = 'chinese'; Dir = 'lindera-cc-cedict'; License = 'CC-CEDICT.txt' }
)
# Coreano e cirílico: só as tabelas (as regras ficam no programa).
foreach ($key in @('korean', 'cyrillic')) {
    $packs += @{ Key = $key; Table = "tools\romanization-packs\tables\$key.json" }
}
foreach ($p in $packs) {
    $dest = Join-Path $dicts $p.Key
    New-Item -ItemType Directory -Force $dest | Out-Null
    if ($p.Table) {
        Copy-Item $p.Table (Join-Path $dest 'table.json')
    } else {
    $built = Get-ChildItem $cache -Recurse -Filter metadata.json |
        Where-Object { $_.Directory.Name -eq $p.Dir } |
        Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if (-not $built) { throw "dicionário $($p.Dir) não encontrado em $cache" }
    Copy-Item (Join-Path $built.DirectoryName '*') $dest
    Copy-Item (Join-Path 'licenses' $p.License) (Join-Path $dest 'LICENSE.txt')
    }
    $zip = Join-Path $out "$($p.Key).zip"
    # tar do Windows (não o do Git, se estiver no PATH): -a escolhe o
    # formato pela extensão (ZIP).
    & "$env:SystemRoot\System32\tar.exe" -a -c -f $zip -C $dest .
    if ($LASTEXITCODE) { throw "tar falhou em $($p.Key)" }
    $hash = (Get-FileHash -Algorithm SHA256 $zip).Hash.ToLower()
    $size = (Get-Item $zip).Length
    Write-Host ("{0,-9} {1}  {2} bytes" -f $p.Key, $hash, $size)
}
Write-Host "`nPronto: $out"
