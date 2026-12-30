param([string]$Saida = (Join-Path $PSScriptRoot 'entrega'))
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Falha na compilação.' }
    New-Item -ItemType Directory -Force -Path $Saida | Out-Null
    $exe = Join-Path $Saida 'GustavoCaptura.exe'
    $setup = Join-Path $Saida 'GustavoCaptura-Setup.exe'
    Copy-Item -LiteralPath 'target/release/GustavoCaptura.exe' -Destination $exe
    Copy-Item -LiteralPath $exe -Destination $setup
    $manifesto = [ordered]@{
        app = 'GustavoCaptura'
        versao = (Select-String '^version = "([^"]+)"$' Cargo.toml | Select-Object -First 1).Matches[0].Groups[1].Value
        sha256 = (Get-FileHash -LiteralPath $setup -Algorithm SHA256).Hash.ToLowerInvariant()
        tamanho = (Get-Item -LiteralPath $setup).Length
        novidades = @(
            'Salvar print também copia a imagem para Ctrl + V'
            'Win + D e Win + M deixam de disparar atalhos do app'
            'Win + Shift + S pode ser usado novamente em qualquer ordem de teclas'
            'Ctrl + Alt + Z mostra o painel sem animação de entrada'
            'Win + Shift + S não prende mais a tecla Windows'
            'Novo ícone próprio do Gustavo Captura, inclusive na bandeja'
        )
    }
    [System.IO.File]::WriteAllText((Join-Path $Saida 'versao.json'), ($manifesto | ConvertTo-Json), [System.Text.UTF8Encoding]::new($false))
} finally {
    Pop-Location
}

