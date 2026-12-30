# Gustavo Captura

Replay, clipes, gravação de tela e prints em um aplicativo separado do GustavoCustomizer.

<p align="center">
  <img src="imagens/icone.png" alt="Ícone do Gustavo Captura" width="112">
</p>

<p align="center">
  <img src="imagens/galeria-clipes.png" alt="Galeria real do Gustavo Captura" width="820">
</p>

## O que tem no app

- **Replay e clipes:** mantém os últimos segundos na memória e salva o trecho quando você usa o atalho.
- **Gravação:** grava a tela inteira ou uma área selecionada, com opções de áudio, resolução e quadros por segundo.
- **Prints:** captura área, tela ou janela; permite anotar, copiar e salvar a imagem.
- **Galeria e cortador:** abre os clipes gravados ou qualquer MP4, corta trechos e organiza os arquivos.
- **Atalhos ajustáveis:** os atalhos podem ser alterados nas opções da galeria.
- **Atualizações:** o app pode consultar um manifesto e validar o instalador baixado por tamanho e SHA-256.

## Galeria

A imagem acima mostra a interface real do app. A galeria lista os clipes e gravações encontrados nas pastas configuradas.

## Atalhos padrão

| Atalho | Ação |
| --- | --- |
| Ctrl + Alt + Z | Abrir ou fechar o painel |
| Alt + F10 | Salvar um clipe do replay |
| Print Screen | Selecionar uma área e anotar o print |
| Ctrl + Print Screen | Capturar o monitor do cursor |
| Shift + Print Screen | Capturar a janela ativa |
| Ctrl + Alt + G | Iniciar ou parar a gravação |
| Ctrl + Alt + Shift + G | Selecionar uma área para gravar |
| Ctrl + Alt + C | Copiar uma cor da tela |

Os atalhos podem ser ajustados na galeria. Se uma combinação estiver ocupada pelo Windows ou por outro programa, use as opções do painel ou o menu do ícone na bandeja.

## Replay

![Opções reais do replay e dos atalhos](imagens/config-replay.png)

Ligue o replay e aguarde alguns segundos antes de salvar o primeiro clipe. É possível ajustar duração, resolução, FPS, qualidade e captura de áudio. O app salva os últimos segundos em memória; o vídeo só é gravado quando você pede para salvar o clipe.

## Prints e gravação

![Opções reais de print do Gustavo Captura](imagens/config-print.png)

![Opções reais de gravação do Gustavo Captura](imagens/config-gravacao.png)

O print de área abre o editor para desenhar, marcar e copiar a imagem. **Salvar** também coloca a imagem na área de transferência para colar com Ctrl + V. Nas opções, você pode configurar os atalhos de print, escolher gravação de tela ou de área e ajustar a qualidade.

## Galeria e corte

Abra **Meus clipes** pelo painel ou pela bandeja. A galeria separa clipes e gravações, permite favoritar e renomear arquivos, abrir a pasta e enviar itens à Lixeira. Use **Abrir MP4** para editar um vídeo que esteja em outra pasta.

No editor, arraste as pontas da faixa ou use **I** e **O** para marcar o início e o fim. **Espaço** pausa ou retoma a prévia. **Salvar corte** cria um novo MP4 na pasta do vídeo original; a opção de cópia menor prepara um arquivo para compartilhar.

## Instalação

Execute `GustavoCaptura-Setup.exe`. O instalador coloca o app em `%LOCALAPPDATA%\Programs\GustavoCaptura` e cria um atalho no menu Iniciar. As opções de atalho na área de trabalho e de inicialização com o Windows são apresentadas durante a instalação. Para remover, use **Aplicativos instalados** nas Configurações do Windows.

O executável portátil `GustavoCaptura.exe` também inicia o aplicativo sem instalar. Ao fechar o painel, o ícone permanece na bandeja; use-o para abrir a galeria, capturar ou sair.

## Arquivos e privacidade

Por padrão, clipes e gravações ficam em **Vídeos > GustavoCaptura** e prints em **Imagens > GustavoCaptura**. As pastas podem ser alteradas em `captura.json`, dentro de `%LOCALAPPDATA%\GustavoCaptura`.

O app mantém o replay na memória enquanto está ligado e só salva um arquivo quando você aciona a captura. A verificação de atualizações fica disponível quando o projeto publica um endereço de release.

## Código-fonte

A base de captura veio do código-fonte da versão 5.11.3 do [GustavoCustomizer](https://github.com/guguloso/gustavo-customizer); este projeto a organiza como um aplicativo independente. Para compilar no Windows com Rust e toolchain GNU funcional, execute:

```powershell
cargo build --release --locked
```

O binário será criado em `target/release/GustavoCaptura.exe`. O script `gerar-entrega.ps1` compila o app, prepara o instalador e gera `versao.json` com o SHA-256 e o tamanho do setup.

## Licença

O projeto é distribuído sob a licença MIT. Veja [`LICENSE`](LICENSE).

