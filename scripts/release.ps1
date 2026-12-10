# Monta o pacote de distribuição do Sonivitra.
#
#   powershell -ExecutionPolicy Bypass -File scripts\release.ps1
#
# Gera em dist\:
#   Sonivitra-<versão>-windows-x64.zip          programa, LICENSE, README e licenses\
#   Sonivitra-<versão>-windows-x64.zip.minisig  assinatura (se o minisign estiver instalado)
#   SHA256SUMS.txt                              soma SHA-256 de cada arquivo acima
#
# Os três vão anexados à release do GitHub (tag v<versão>). O programa só
# instala uma atualização se a soma e a assinatura conferirem.
#
# Assinatura: `winget install jedisct1.minisign`, depois `minisign -G` uma vez
# (a chave secreta fica em %USERPROFILE%\.minisign\minisign.key; guarde a senha
# e um backup dela fora do repositório). A chave pública (linha "RW...") vai em
# crates/update/src/lib.rs, PUBLIC_KEY.

param(
    [string]$Key = "$env:USERPROFILE\.minisign\minisign.key",
    [switch]$NoSign
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"([^"]+)"' |
    Select-Object -First 1).Matches[0].Groups[1].Value
$name = "Sonivitra-$version-windows-x64"
Write-Host "Sonivitra $version"

cargo build --release --locked
if ($LASTEXITCODE) { throw 'cargo build falhou' }

$dist = Join-Path $root 'dist'
$stage = Join-Path $dist 'Sonivitra'
if (Test-Path $dist) { Remove-Item -Recurse -Force $dist }
New-Item -ItemType Directory -Force $stage | Out-Null

Copy-Item target\release\Sonivitra.exe $stage
Copy-Item target\release\sonivitra-diag.exe $stage
Copy-Item LICENSE, README.md $stage
Copy-Item -Recurse licenses (Join-Path $stage 'licenses')

# Textos de licença das bibliotecas Rust usadas no programa (as que vão no
# executável, sem as de teste e de compilação).
$third = Join-Path $stage 'licenses\rust'
New-Item -ItemType Directory -Force $third | Out-Null
$used = @{}
foreach ($p in @('sonivitra', 'sonivitra-diagnostics')) {
    cargo tree -p $p -e normal --prefix none -f '{p}' --target x86_64-pc-windows-msvc |
        ForEach-Object { if ($_ -match '^(\S+) v(\S+)') { $used["$($Matches[1]) $($Matches[2])"] = $true } }
}
$meta = cargo metadata --format-version 1 --locked | ConvertFrom-Json
$list = @()
$mit = @'
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
'@
foreach ($pkg in $meta.packages) {
    if (-not $used.ContainsKey("$($pkg.name) $($pkg.version)")) { continue }
    if ($pkg.source -eq $null) { continue }  # crates do próprio projeto
    $dir = Split-Path -Parent $pkg.manifest_path
    $texts = Get-ChildItem $dir -File | Where-Object { $_.Name -match '^(LICEN[CS]E|COPYING|NOTICE|UNLICENSE)' }
    $dest = Join-Path $third "$($pkg.name)-$($pkg.version)"
    New-Item -ItemType Directory -Force $dest | Out-Null
    $texts | Copy-Item -Destination $dest
    $list += "$($pkg.name) $($pkg.version) — $($pkg.license)"
    if (-not $texts) {
        # Alguns pacotes declaram a licença sem trazer o texto: grava o texto
        # padrão com os autores e o repositório declarados.
        if ($pkg.license -match 'MIT') {
            $authors = ($pkg.authors -join ', ')
            if (-not $authors) { $authors = 'os autores do projeto' }
            @(
                "$($pkg.name) $($pkg.version) declara a licença $($pkg.license) no Cargo.toml,"
                "mas o pacote publicado não traz o texto. Repositório: $($pkg.repository)"
                ''
                'MIT License'
                ''
                "Copyright (c) $authors"
                ''
                $mit
            ) | Set-Content -Encoding utf8 (Join-Path $dest 'LICENSE-MIT.txt')
        } else {
            Write-Warning "$($pkg.name) $($pkg.version): sem arquivo de licença ($($pkg.license))"
        }
    }
}
$list | Sort-Object | Set-Content -Encoding utf8 (Join-Path $third 'LISTA.txt')
Write-Host "$($list.Count) bibliotecas Rust com licença copiada"

# O ZIP não guarda datas anteriores a 1980 (alguns arquivos do registro têm 1970).
$now = Get-Date
Get-ChildItem $stage -Recurse | ForEach-Object { $_.LastWriteTime = $now }
$zip = Join-Path $dist "$name.zip"
Compress-Archive -Path $stage -DestinationPath $zip
Remove-Item -Recurse -Force $stage

if (-not $NoSign) {
    $minisign = Get-Command minisign -ErrorAction SilentlyContinue
    if (-not $minisign) {
        Write-Warning 'minisign não encontrado: pacote sem assinatura (o programa só vai oferecer a página da release).'
    } elseif (-not (Test-Path $Key)) {
        Write-Warning "chave $Key não encontrada: rode 'minisign -G' uma vez."
    } else {
        & $minisign.Source -S -s $Key -m $zip -t "Sonivitra $version"
        if ($LASTEXITCODE) { throw 'minisign falhou' }
    }
}

$sums = Get-ChildItem $dist -File | Where-Object Name -ne 'SHA256SUMS.txt' | ForEach-Object {
    "$((Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower())  $($_.Name)"
}
[IO.File]::WriteAllLines((Join-Path $dist 'SHA256SUMS.txt'), [string[]]$sums)
Get-ChildItem $dist | Format-Table Name, Length -AutoSize
Write-Host "Pronto. Anexe os arquivos de dist\ à release v$version no GitHub."
